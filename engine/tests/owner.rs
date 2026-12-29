//! When macOS must confirm the owner. One test: it changes this process's environment.

use paperbeaver::paperwork::{presence, vault};

/// Only the test key turns the prompt off: it cannot open real data. A temp folder alone
/// may hold a copy of the real files.
#[test]
fn a_temp_folder_without_the_test_key_still_needs_the_owner() {
    let d = std::env::temp_dir().join(format!("paperbeaver-owner-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    // SAFETY: the only test in this binary, and it starts no thread.
    unsafe {
        std::env::set_var("PAPERBEAVER_PRIVATE", &d);
        std::env::remove_var(vault::TEST_KEY_ENV);
    }
    assert!(vault::test_home());
    assert!(presence::needs_owner());
    // SAFETY: as above.
    unsafe { std::env::set_var(vault::TEST_KEY_ENV, "ab".repeat(32)) };
    assert!(!presence::needs_owner());
    std::fs::remove_dir_all(d).unwrap();
}
