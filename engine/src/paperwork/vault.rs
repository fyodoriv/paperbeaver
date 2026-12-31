//! Encryption at rest for paperwork (ported from sidequest, decision 0016).
//!
//! AES-256-GCM with a 32-byte key in the macOS Keychain, never in a file.
//! The file format is the sidequest one, byte for byte (`SQV1`, nonce, tag,
//! body; AAD `sidequest-vault:v1:<purpose>`), so the owner's moved files open
//! unchanged. Threat model: `docs/threat-model.md`.
//!
//! Lifecycle scope: the key lives for one call. `with_key` holds it in a
//! thread-local for one paperwork update and drops it when that returns.

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use std::cell::RefCell;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const MAGIC: &[u8; 4] = b"SQV1";
pub const SERVICE: &str = "paperbeaver";
/// Older apps that held the same key, newest first: read once and copied to `SERVICE`.
pub const LEGACY_SERVICES: &[&str] = &["loonleaf", "cashcast", "sidequest"];
pub const ACCOUNT: &str = "paperwork-key";
pub const TEST_KEY_ENV: &str = "PAPERBEAVER_TEST_VAULT_KEY";

fn aad(purpose: &str) -> Vec<u8> {
    format!("sidequest-vault:v1:{purpose}").into_bytes()
}

fn random(n: usize) -> Vec<u8> {
    let mut b = vec![0u8; n];
    getrandom::fill(&mut b).expect("system random source");
    b
}

pub fn seal(key: &[u8; 32], plain: &[u8], purpose: &str) -> Vec<u8> {
    let mut nonce = [0u8; 12];
    nonce.copy_from_slice(&random(12));
    let c = Aes256Gcm::new(key.into());
    let a = aad(purpose);
    let ct = c
        .encrypt(
            &Nonce::from(nonce),
            Payload {
                msg: plain,
                aad: &a,
            },
        )
        .expect("aes-gcm seal");
    // aes-gcm appends the tag; the file keeps it before the body.
    let (body, tag) = ct.split_at(ct.len() - 16);
    let mut out = Vec::with_capacity(32 + body.len());
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&nonce);
    out.extend_from_slice(tag);
    out.extend_from_slice(body);
    out
}

pub fn open(key: &[u8; 32], blob: &[u8], purpose: &str) -> Result<Vec<u8>, String> {
    if blob.len() < 32 || &blob[..4] != MAGIC {
        return Err("not a paperwork vault file".into());
    }
    let mut ct = blob[32..].to_vec();
    ct.extend_from_slice(&blob[16..32]);
    let a = aad(purpose);
    let mut nonce = [0u8; 12];
    nonce.copy_from_slice(&blob[4..16]);
    Aes256Gcm::new(key.into())
        .decrypt(&Nonce::from(nonce), Payload { msg: &ct, aad: &a })
        .map_err(|_| "the vault file was changed or the key is wrong; nothing was read".into())
}

/// The system's own temp folders. Fixed: `TMPDIR` could name any folder, and a test
/// home needs no Touch ID.
const TEMP_ROOTS: [&str; 3] = ["/private/var/folders", "/private/tmp", "/tmp"];

/// True when the private root is in a system temp folder (a test home), and so is all
/// that its `paperwork` folders, and each user's, hold or point to.
pub fn test_home() -> bool {
    let root = crate::paths::private_root();
    if !in_temp(&root) || !in_temp(&root.join("users")) {
        return false;
    }
    let mut at = paperwork_folders();
    while let Some(p) = at.pop() {
        if !in_temp(&p) {
            return false;
        }
        // A link is judged by its target above, and not walked.
        if std::fs::symlink_metadata(&p).is_ok_and(|m| m.is_dir()) {
            at.extend(
                std::fs::read_dir(&p)
                    .into_iter()
                    .flatten()
                    .flatten()
                    .map(|e| e.path()),
            );
        }
    }
    true
}

/// True when `p`, its links followed (to targets that do not exist, too), is in a system
/// temp folder.
fn in_temp(p: &Path) -> bool {
    let mut p = p.to_path_buf();
    // A bounded walk: a loop of links is no test home.
    for _ in 0..16 {
        let link = p
            .ancestors()
            .find_map(|a| std::fs::read_link(a).ok().map(|to| (a.to_path_buf(), to)));
        let real = crate::paths::resolve_path(&p);
        match link {
            // `resolve_path` cannot follow a link to nothing, so follow it by hand.
            Some((at, to)) if !p.exists() => {
                let rest = p.strip_prefix(&at).unwrap_or(Path::new("")).to_path_buf();
                p = at.parent().unwrap_or(Path::new("/")).join(to).join(rest);
            }
            _ => return TEMP_ROOTS.iter().any(|t| real.starts_with(t)),
        }
    }
    false
}

/// Every `paperwork` folder in the data folder: the owner's and each `--user`'s.
pub fn paperwork_folders() -> Vec<PathBuf> {
    let root = crate::paths::private_root();
    let users = std::fs::read_dir(root.join("users"));
    std::iter::once(root.clone())
        .chain(users.into_iter().flatten().flatten().map(|e| e.path()))
        .map(|d| d.join("paperwork"))
        .collect()
}

/// True when any sealed file exists. A folder that cannot be read counts as yes.
fn any_sealed() -> bool {
    let mut dirs = paperwork_folders();
    while let Some(d) = dirs.pop() {
        let names = match std::fs::read_dir(&d) {
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => return true,
        };
        for p in names.flatten().map(|e| e.path()) {
            if p.is_dir() {
                dirs.push(p);
            } else if p.extension().is_some_and(|x| x == "sqv") {
                return true;
            }
        }
    }
    false
}

/// False when this key does not open a tracker or an application draft that already exists.
fn opens_what_exists(k: &[u8; 32]) -> bool {
    paperwork_folders()
        .iter()
        .flat_map(|d| {
            [
                (d.join("state.sqv"), super::store::STATE_PURPOSE),
                (
                    d.join("citizenship/answers.sqv"),
                    super::citizenship::draft::PURPOSE,
                ),
            ]
        })
        .filter_map(|(f, purpose)| std::fs::read(f).ok().map(|blob| (blob, purpose)))
        .all(|(blob, purpose)| open(k, &blob, purpose).is_ok())
}

fn security_on_path() -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|d| d.join("security"))
        .find(|p| p.exists())
}

/// Tests and test homes never reach the real Keychain: only a fake `security` first on PATH.
fn keychain_off() -> bool {
    if test_home() {
        return match security_on_path() {
            None => true,
            Some(b) => std::fs::canonicalize(&b).unwrap_or(b) == Path::new("/usr/bin/security"),
        };
    }
    !cfg!(target_os = "macos")
}

/// True when the test key opens the vault: nothing real can be read then.
pub fn test_key_in_use() -> bool {
    std::env::var_os(TEST_KEY_ENV).is_some() && test_home()
}

fn parse_hex(hex: &str) -> Option<[u8; 32]> {
    if hex.len() != 64
        || !hex
            .bytes()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
    {
        return None;
    }
    let mut k = [0u8; 32];
    for (i, k) in k.iter_mut().enumerate() {
        *k = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(k)
}

fn to_hex(k: &[u8]) -> String {
    k.iter().map(|b| format!("{b:02x}")).collect()
}

fn test_key() -> Result<Option<[u8; 32]>, String> {
    // var_os, like `test_key_in_use`: a value that is not UTF-8 is a wrong key, never "no test key".
    let Some(hex) = std::env::var_os(TEST_KEY_ENV) else {
        return Ok(None);
    };
    if !test_home() {
        return Err(format!(
            "{TEST_KEY_ENV} works only for a test data folder; unset it"
        ));
    }
    hex.to_str()
        .and_then(parse_hex)
        .map(Some)
        .ok_or_else(|| format!("{TEST_KEY_ENV} must be 64 hex"))
}

/// The `security` the vault starts: macOS's own, never one picked by PATH (a relative entry
/// picks from the current folder). Only a test folder may put a fake first on PATH.
pub fn security_program() -> &'static str {
    if test_home() {
        "security"
    } else {
        "/usr/bin/security"
    }
}

/// Only exit 44 (no such item) means "no key yet". Any other failure stops
/// here, so a passing glitch never makes a new key over the old one.
fn keychain_read(service: &str) -> Result<Option<[u8; 32]>, String> {
    let out = Command::new(security_program())
        .args(["find-generic-password", "-s", service, "-a", ACCOUNT, "-w"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .map_err(|_| "could not run security for the paperwork key".to_string())?;
    if out.status.code() == Some(44) {
        return Ok(None);
    }
    if !out.status.success() {
        return Err("could not read the paperwork key from the Keychain (is it locked?)".into());
    }
    let hex = String::from_utf8_lossy(&out.stdout).trim().to_string();
    parse_hex(&hex).map(Some).ok_or_else(|| {
        "the paperwork Keychain item does not hold a key; nothing was changed".into()
    })
}

/// No -U: never replace an existing item, whose key may still open the data.
pub fn keychain_write_command(hex: &str) -> String {
    format!("add-generic-password -s {SERVICE} -a {ACCOUNT} -l \"paperbeaver\" -w {hex}\n")
}

/// The key goes in on stdin (`security -i`), never as an argument.
fn keychain_write(k: &[u8; 32]) -> Result<(), String> {
    let mut child = Command::new(security_program())
        .arg("-i")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "could not run security".to_string())?;
    child
        .stdin
        .take()
        .ok_or("no stdin")?
        .write_all(keychain_write_command(&to_hex(k)).as_bytes())
        .map_err(|_| "could not write to security".to_string())?;
    child
        .wait()
        .map_err(|_| "security did not finish".to_string())?;
    Ok(())
}

thread_local! {
    static HELD: RefCell<Option<[u8; 32]>> = const { RefCell::new(None) };
}

/// Run `f` with this key for every sealed read and write inside it.
pub fn with_key<T>(k: [u8; 32], f: impl FnOnce() -> T) -> T {
    HELD.with(|h| *h.borrow_mut() = Some(k));
    struct Drop0;
    impl Drop for Drop0 {
        fn drop(&mut self) {
            HELD.with(|h| *h.borrow_mut() = None);
        }
    }
    let _g = Drop0;
    f()
}

/// The key if one exists; None when none was made yet. A key found only in an
/// older app's item is copied to the paperbeaver item first; the old item stays.
pub fn key() -> Result<Option<[u8; 32]>, String> {
    if let Some(k) = HELD.with(|h| *h.borrow()) {
        return Ok(Some(k));
    }
    if let Some(k) = test_key()? {
        return Ok(Some(k));
    }
    if keychain_off() {
        return Ok(None);
    }
    if let Some(k) = keychain_read(SERVICE)? {
        return Ok(Some(k));
    }
    for service in LEGACY_SERVICES {
        if let Some(old) = keychain_read(service)?.filter(opens_what_exists) {
            keychain_write(&old)?;
            return match keychain_read(SERVICE)? {
                Some(back) if back == old => Ok(Some(old)),
                _ => {
                    Err("could not copy the paperwork key to the paperbeaver Keychain item".into())
                }
            };
        }
    }
    Ok(None)
}

/// The key, made and saved in the Keychain on first use.
pub fn ensure_key() -> Result<[u8; 32], String> {
    if let Some(k) = key()? {
        return Ok(k);
    }
    if keychain_off() {
        return Err(format!(
            "no vault key: paperwork keeps its key in the macOS Keychain (tests set {TEST_KEY_ENV})"
        ));
    }
    // Sealed files with no key: a new key could never open them, and would hide the loss.
    if any_sealed() {
        return Err(
            "the paperwork key is missing from the Keychain, and sealed files exist; nothing was changed"
                .into(),
        );
    }
    let mut k = [0u8; 32];
    k.copy_from_slice(&random(32));
    keychain_write(&k)?;
    keychain_read(SERVICE)?
        .ok_or_else(|| "could not save the paperwork key in the Keychain (is it unlocked?)".into())
}

/// The key a write to this file needs: never a new key over data it could not open.
pub fn key_for(path: &Path) -> Result<[u8; 32], String> {
    if !path.exists() {
        return ensure_key();
    }
    key()?.ok_or_else(|| "the paperwork key is missing from the Keychain; nothing was read".into())
}

pub fn where_() -> String {
    if std::env::var_os(TEST_KEY_ENV).is_some() {
        return format!("test key ({TEST_KEY_ENV})");
    }
    if keychain_off() {
        return "none (Keychain off for test homes)".into();
    }
    format!("macOS Keychain, service {SERVICE}, account {ACCOUNT}")
}

/// Makes `path` private. Every folder this makes is mode 700, from its first moment. A folder
/// below `root` that an older version left open is closed too. `root` is the private folder
/// the caller works under: it and every folder above it are the owner's and never change.
pub fn private_dir(root: &Path, path: &Path) -> Result<PathBuf, String> {
    let mut maker = std::fs::DirBuilder::new();
    maker.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        maker.mode(0o700);
    }
    maker
        .create(path)
        .map_err(|e| format!("cannot create {}: {e}", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let keep = crate::paths::resolve_path(root);
        // Below the root by its real place, or by its name: a link inside the root still
        // closes what it points to, but never the root or a folder above it.
        let below = |folder: &&Path| {
            let real = crate::paths::resolve_path(folder);
            let named = folder.starts_with(root)
                && !folder
                    .components()
                    .any(|c| c == std::path::Component::ParentDir);
            !keep.starts_with(&real) && (named || real.starts_with(&keep))
        };
        for folder in path.ancestors().take_while(below) {
            std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o700))
                .map_err(|e| format!("cannot protect {}: {e}", folder.display()))?;
        }
    }
    Ok(path.to_path_buf())
}

/// The folder a file is in. A bare file name is in the one the command runs in.
pub fn folder_of(path: &Path) -> &Path {
    match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    }
}

/// The new file is on disk (fsync) before it replaces the old one, and the
/// folder after: a power cut leaves the old file or the new one.
pub fn write_sealed(path: &Path, plain: &[u8], purpose: &str) -> Result<(), String> {
    let folder = private_dir(&crate::paths::private_root(), folder_of(path))?;
    let blob = seal(&ensure_key()?, plain, purpose);
    let tmp = PathBuf::from(format!("{}.{}.tmp", path.display(), to_hex(&random(4))));
    let err = |e: std::io::Error| format!("cannot write {}: {e}", path.display());
    {
        let mut o = std::fs::OpenOptions::new();
        o.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            o.mode(0o600);
        }
        let mut f = o.open(&tmp).map_err(err)?;
        f.write_all(&blob).map_err(err)?;
        f.sync_all().map_err(err)?;
    }
    std::fs::rename(&tmp, path).map_err(err)?;
    std::fs::File::open(&folder)
        .and_then(|d| d.sync_all())
        .map_err(err)?;
    Ok(())
}

/// The plain bytes, or None when the file does not exist yet.
pub fn read_sealed(path: &Path, purpose: &str) -> Result<Option<Vec<u8>>, String> {
    if !path.exists() {
        return Ok(None);
    }
    let k = key()?.ok_or("the paperwork key is missing from the Keychain; nothing was read")?;
    let blob = std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    open(&k, &blob, purpose).map(Some)
}
