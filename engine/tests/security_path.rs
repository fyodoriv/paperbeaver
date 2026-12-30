//! Outside a test folder the key goes to and comes from macOS's own `security`, never one
//! picked by PATH (a relative entry picks from the current folder). Nothing is run here.
//! One test: it changes this process's environment.
use paperbeaver::paperwork::vault;

#[test]
fn a_real_folder_uses_the_system_security_program() {
    let tmp = std::env::temp_dir().join(format!("paperbeaver-security-{}", std::process::id()));
    // SAFETY: this binary has one test, so no other thread reads the environment.
    unsafe {
        std::env::set_var("PAPERBEAVER_SETTINGS", tmp.join("settings.toml"));
        std::env::set_var(
            "PAPERBEAVER_PRIVATE",
            "/nonexistent-paperbeaver-real-folder",
        );
    }
    assert_eq!(vault::security_program(), "/usr/bin/security");
    // A test folder may put a fake first on PATH.
    unsafe { std::env::set_var("PAPERBEAVER_PRIVATE", tmp.join("private")) };
    assert_eq!(vault::security_program(), "security");
}
