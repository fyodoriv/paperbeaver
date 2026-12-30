//! A temp data folder is no test home when a folder inside it leads out of the temp
//! folders: the test key and no Touch ID would then reach real files.
//! One test: it changes this process's environment.
use paperbeaver::paperwork::vault;
use std::os::unix::fs::symlink;
use std::path::Path;

#[test]
fn a_link_that_leaves_the_temp_folders_ends_the_test_home() {
    let tmp = std::env::temp_dir().join(format!("paperbeaver-home-{}", std::process::id()));
    let outside = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/not-temp-home")
        .join(std::process::id().to_string());
    std::fs::create_dir_all(&outside).unwrap();
    // SAFETY: this binary has one test, so no other thread reads the environment.
    unsafe { std::env::set_var("PAPERBEAVER_SETTINGS", tmp.join("settings.toml")) };
    for (i, link) in [
        "users/sam/paperwork",
        "users/sam",
        "paperwork/citizenship",
        "users/sam/paperwork/citizenship/answers.sqv",
    ]
    .iter()
    .enumerate()
    {
        let home = tmp.join(i.to_string());
        let at = home.join(link);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        unsafe { std::env::set_var("PAPERBEAVER_PRIVATE", &home) };
        assert!(vault::test_home(), "{link}: before the link");
        // A target that does not exist yet counts too.
        symlink(outside.join(format!("to-{i}")), &at).unwrap();
        assert!(!vault::test_home(), "{link}");
    }
    let _ = std::fs::remove_dir_all(&outside);
    let _ = std::fs::remove_dir_all(&tmp);
}
