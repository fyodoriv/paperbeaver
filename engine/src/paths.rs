//! Where things live: the repo, the settings file and the private data folder.
//!
//! Order for the data folder: `$PAPERBEAVER_PRIVATE` (tests), then `data` in the
//! settings file, then `private/` in the repo. The sealed files are in its
//! `paperwork/` folder. `--user NAME` picks `users/NAME/` inside it instead.

use std::path::{Path, PathBuf};

fn env(key: &str) -> Option<String> {
    std::env::var(key).ok().filter(|v| !v.is_empty())
}

/// The repo root: `$PAPERBEAVER_ROOT` (set by `bin/paperbeaver`), else three
/// folders above the binary (`engine/target/release/`).
pub fn root() -> PathBuf {
    if let Some(r) = env("PAPERBEAVER_ROOT") {
        return resolve_path(Path::new(&r));
    }
    let exe = std::env::current_exe().unwrap_or_default();
    resolve_path(exe.ancestors().nth(4).unwrap_or(Path::new(".")))
}

/// Absolute, with the links of the part that exists resolved.
pub fn resolve_path(p: &Path) -> PathBuf {
    let abs = std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf());
    let mut rest = vec![];
    let mut at = abs.as_path();
    loop {
        if let Ok(mut real) = std::fs::canonicalize(at) {
            real.extend(rest.iter().rev());
            return real;
        }
        let (Some(name), Some(up)) = (at.file_name(), at.parent()) else {
            return abs;
        };
        rest.push(name);
        at = up;
    }
}

pub fn settings_file() -> PathBuf {
    if let Some(f) = env("PAPERBEAVER_SETTINGS") {
        return PathBuf::from(f);
    }
    PathBuf::from(env("HOME").unwrap_or_default()).join(".config/paperbeaver/settings.toml")
}

/// The settings a person may change: key, default, what it does.
pub const SETTINGS: &[(&str, &str, &str)] = &[(
    "data",
    "private/ in this repo",
    "the folder that holds your sealed paperwork (a full path)",
)];

fn read_settings() -> Result<toml::Table, String> {
    let f = settings_file();
    match std::fs::read_to_string(&f) {
        Ok(t) => t
            .parse()
            .map_err(|_| format!("{} is not valid TOML; fix or delete it", f.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(toml::Table::new()),
        Err(e) => Err(format!("cannot read {}: {e}", f.display())),
    }
}

pub fn setting(key: &str) -> Result<Option<String>, String> {
    match read_settings()?.get(key) {
        None => Ok(None),
        Some(toml::Value::String(v)) => Ok(Some(v.clone())),
        Some(_) => Err(format!(
            "{key} in {} must be text in quotes",
            settings_file().display()
        )),
    }
}

/// The one validating setter. An empty value goes back to the default.
pub fn set_setting(key: &str, value: &str) -> Result<(), String> {
    if !SETTINGS.iter().any(|(k, _, _)| *k == key) {
        let known: Vec<&str> = SETTINGS.iter().map(|(k, _, _)| *k).collect();
        return Err(format!(
            "no setting '{key}'; settings: {}",
            known.join(", ")
        ));
    }
    let mut t = read_settings()?;
    if value.is_empty() {
        t.remove(key);
    } else {
        let p = Path::new(value);
        if !p.is_absolute() || !p.is_dir() {
            return Err("data must be the full path of a folder that exists".into());
        }
        t.insert(key.into(), toml::Value::String(value.into()));
    }
    let f = settings_file();
    let err = |e: std::io::Error| format!("cannot write {}: {e}", f.display());
    if let Some(d) = f.parent() {
        std::fs::create_dir_all(d).map_err(err)?;
    }
    std::fs::write(&f, t.to_string()).map_err(err)
}

/// Where the data folder is. A broken setting never falls back to the
/// default: an empty tracker must not look like lost work.
pub fn data_root() -> Result<PathBuf, String> {
    if let Some(p) = env("PAPERBEAVER_PRIVATE") {
        return Ok(resolve_path(Path::new(&p)));
    }
    match setting("data")? {
        Some(p) if !Path::new(&p).is_dir() => Err(format!(
            "the data folder in {} does not exist: {p}. Fix it: bin/paperbeaver config set data <folder>",
            settings_file().display()
        )),
        Some(p) => Ok(resolve_path(Path::new(&p))),
        None => Ok(own_root()),
    }
}

/// The default data folder: `private/` in this repo.
pub fn own_root() -> PathBuf {
    resolve_path(&root().join("private"))
}

pub fn private_root() -> PathBuf {
    data_root().unwrap_or_else(|_| own_root())
}

/// `^[a-z0-9][a-z0-9-]{0,31}$`
pub fn valid_name(name: &str) -> bool {
    let b = name.as_bytes();
    (1..=32).contains(&b.len())
        && b[0] != b'-'
        && b.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
}

/// The person's folder: `--user`, then `$PAPERBEAVER_USER`, then the data folder itself.
pub fn home(user: Option<&str>) -> Result<PathBuf, String> {
    let root = data_root()?;
    let Some(u) = user.map(str::to_string).or_else(|| env("PAPERBEAVER_USER")) else {
        return Ok(root);
    };
    if !valid_name(&u) {
        return Err(
            "a user name has 1 to 32 of a-z, 0-9 and -, and starts with a letter or digit".into(),
        );
    }
    Ok(root.join("users").join(u))
}
