//! The caller's environment and current folder must not choose what runs as the owner check. The script here
//! only says no, so no real prompt can show. One test: it changes this process's environment and folder.
#![cfg(target_os = "macos")]
use paperbeaver::paperwork::presence;
use std::os::unix::fs::PermissionsExt;

#[test]
fn the_callers_environment_cannot_answer_for_the_owner() {
    let dir = std::env::temp_dir().join(format!("paperbeaver-presence-{}", std::process::id()));
    let bin = dir.join("usr/bin");
    std::fs::create_dir_all(&bin).unwrap();
    let ran = dir.join("fake-ran");
    for name in ["xcrun", "swift-frontend"] {
        let f = bin.join(name);
        std::fs::write(&f, format!("#!/bin/sh\n: > '{}'\nexit 0\n", ran.display())).unwrap();
        std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let no = "import Foundation\nexit(1)\n";
    for (var, value) in [
        ("DEVELOPER_DIR", dir.clone()),
        (
            "SWIFT_DRIVER_SWIFT_FRONTEND_EXEC",
            bin.join("swift-frontend"),
        ),
    ] {
        // SAFETY: this binary has one test, so no other thread reads the environment.
        unsafe { std::env::set_var(var, &value) };
        let said_yes = presence::run_swift(no, "test");
        unsafe { std::env::remove_var(var) };
        assert!(!said_yes && !ran.exists(), "{var} ran the caller's program");
    }
    // `swift` looks for `swift-frontend` in the current folder first.
    let here = std::env::current_dir().unwrap();
    std::env::set_current_dir(&bin).unwrap();
    let said_yes = presence::run_swift(no, "test");
    std::env::set_current_dir(here).unwrap();
    assert!(
        !said_yes && !ran.exists(),
        "the current folder's program ran"
    );
    // The empty environment is enough for swift to run a script at all.
    assert!(presence::run_swift("import Foundation\nexit(0)\n", "test"));
    let _ = std::fs::remove_dir_all(&dir);
}
