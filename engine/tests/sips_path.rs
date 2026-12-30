//! `proof` hands the owner's image to macOS's own `sips`, never one picked by PATH.
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

#[test]
fn proof_never_runs_a_sips_found_on_path() {
    let d = std::env::temp_dir().join(format!("paperbeaver-sips-{}", std::process::id()));
    let bin = d.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let seen = d.join("fake-ran");
    let fake = bin.join("sips");
    std::fs::write(&fake, format!("#!/bin/sh\ntouch '{}'\n", seen.display())).unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
    let image = d.join("card.png");
    std::fs::write(&image, "synthetic").unwrap();
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    let out = Command::new(env!("CARGO_BIN_EXE_paperbeaver"))
        .args(["citizenship", "proof", "pr_date"])
        .arg(&image)
        .args(["--source", "synthetic"])
        .env("PATH", path)
        .env("PAPERBEAVER_ROOT", &d)
        .env("PAPERBEAVER_PRIVATE", d.join("private"))
        .env("PAPERBEAVER_SETTINGS", d.join("settings.toml"))
        .env("PAPERBEAVER_TEST_VAULT_KEY", "ab".repeat(32))
        .env_remove("PAPERBEAVER_USER")
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(!seen.exists(), "the sips on PATH ran");
}
