//! A test key that is not UTF-8 is a wrong key. It must not turn the owner check off and then
//! let the program take the key from `security`.
#![cfg(unix)]

use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;

#[test]
fn a_test_key_that_is_not_utf8_never_reads_the_keychain() {
    let d = std::env::temp_dir().join(format!("paperbeaver-odd-key-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let ran = d.join("ran");
    let fake = d.join("security");
    std::fs::write(
        &fake,
        format!("#!/bin/sh\necho \"$1\" >> '{}'\nexit 1\n", ran.display()),
    )
    .unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::write(d.join("a.toml"), "city = \"Halifax\"\n").unwrap();
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_paperbeaver"))
        .args(["citizenship", "put"])
        .arg(d.join("a.toml"))
        .env("PATH", format!("{}:/usr/bin:/bin", d.display()))
        .env("HOME", &d)
        .env("PAPERBEAVER_PRIVATE", &d)
        .env("PAPERBEAVER_SETTINGS", d.join("s.toml"))
        .env(
            "PAPERBEAVER_TEST_VAULT_KEY",
            std::ffi::OsStr::from_bytes(b"\xff"),
        )
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&o.stderr).into_owned();
    let asked = ran.exists();
    std::fs::remove_dir_all(&d).unwrap();
    assert!(!asked, "the program asked `security` for a key: {err}");
    assert_eq!(o.status.code(), Some(2));
    assert!(err.contains("must be 64 hex"), "{err}");
}
