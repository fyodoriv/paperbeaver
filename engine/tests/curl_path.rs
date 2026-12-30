//! Outside a test folder, the live page check runs macOS's own `curl`.
//! One test: it changes this process's environment.
use paperbeaver::http;

#[test]
fn a_real_folder_uses_the_system_curl() {
    let tmp = std::env::temp_dir().join(format!("paperbeaver-curl-{}", std::process::id()));
    // SAFETY: this binary has one test, so no other thread reads the environment.
    unsafe {
        std::env::set_var("PAPERBEAVER_SETTINGS", tmp.join("settings.toml"));
        std::env::set_var(
            "PAPERBEAVER_PRIVATE",
            "/nonexistent-paperbeaver-real-folder",
        );
    }
    let real = if cfg!(target_os = "macos") {
        "/usr/bin/curl"
    } else {
        "curl"
    };
    assert_eq!(http::curl_program(), real);
    // A test folder may put a fake first on PATH.
    unsafe { std::env::set_var("PAPERBEAVER_PRIVATE", tmp.join("private")) };
    assert_eq!(http::curl_program(), "curl");
}
