//! The `paperbeaver` command itself: settings, the data folder, the copy and the
//! processes from JSON. Synthetic data only, in temp folders.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn temp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("paperbeaver-app-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::canonicalize(d).unwrap()
}

/// Runs the real binary with its own root and settings; `private` pins the data folder.
fn run(dir: &Path, private: bool, args: &[&str]) -> (i32, String, String) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_paperbeaver"));
    c.args(args)
        .env("PAPERBEAVER_ROOT", dir)
        .env("PAPERBEAVER_SETTINGS", dir.join("settings.toml"))
        .env_remove("PAPERBEAVER_USER")
        .env_remove("PAPERBEAVER_PRIVATE")
        .env("PAPERBEAVER_TEST_VAULT_KEY", "ab".repeat(32));
    if private {
        c.env("PAPERBEAVER_PRIVATE", dir.join("private"));
    }
    let Output {
        status,
        stdout,
        stderr,
    } = c.output().unwrap();
    let text = |b| String::from_utf8(b).unwrap();
    (status.code().unwrap(), text(stdout), text(stderr))
}

#[test]
fn list_shows_every_process_and_short_names_work() {
    let d = temp("list");
    let (code, out, _) = run(&d, true, &["list"]);
    assert_eq!(code, 0);
    for title in [
        "Canadian citizenship (adult)",
        "passport",
        "permanent resident card",
    ] {
        assert!(out.contains(title), "{title} is missing:\n{out}");
    }
    for word in ["citizenship", "passport", "pr-card"] {
        let (code, out, err) = run(&d, true, &["steps", word]);
        assert_eq!((code, err.as_str()), (0, ""), "{word}: {out}");
        assert!(
            out.lines().filter(|l| l.starts_with("  ")).count() > 8,
            "{out}"
        );
    }
}

#[test]
fn a_missing_data_folder_is_an_error_and_never_an_empty_tracker() {
    let d = temp("data");
    let data = d.join("elsewhere");
    std::fs::create_dir(&data).unwrap();
    let (code, _, err) = run(
        &d,
        false,
        &["config", "set", "data", data.to_str().unwrap()],
    );
    assert_eq!((code, err.as_str()), (0, ""));
    assert_eq!(run(&d, false, &["list"]).0, 0);
    std::fs::remove_dir_all(&data).unwrap();
    let (code, out, err) = run(&d, false, &["list"]);
    assert_eq!((code, out.as_str()), (2, ""));
    assert!(
        err.contains("does not exist") && err.contains("config set data"),
        "{err}"
    );
}

#[test]
fn settings_refuse_unknown_keys_and_folders_that_do_not_exist() {
    let d = temp("settings");
    for (key, value) in [
        ("colour", "red"),
        ("data", "relative"),
        ("data", "/no/such"),
    ] {
        assert_eq!(
            run(&d, false, &["config", "set", key, value]).0,
            2,
            "{key} {value}"
        );
    }
    assert!(!d.join("settings.toml").exists());
}

#[test]
fn adopt_an_agent_cannot_copy_the_sealed_files() {
    let d = temp("adopt");
    let (code, out, _) = run(&d, false, &["adopt"]);
    assert_eq!(code, 2);
    assert!(out.contains("only you"), "{out}");
    assert!(!d.join("private").exists());
}

#[test]
fn adopt_copy_is_exact_keeps_the_source_and_refuses_an_existing_target() {
    let d = temp("copy");
    let (from, to) = (d.join("from"), d.join("own/paperwork"));
    std::fs::create_dir_all(from.join("docs")).unwrap();
    std::fs::write(from.join("a.sqv"), b"CANARY-A").unwrap();
    std::fs::write(from.join("docs/b.sqv"), b"CANARY-B").unwrap();
    assert_eq!(paperbeaver::app::copy_sealed(&from, &to), Ok(2));
    assert_eq!(std::fs::read(to.join("docs/b.sqv")).unwrap(), b"CANARY-B");
    assert_eq!(std::fs::read(from.join("a.sqv")).unwrap(), b"CANARY-A");
    let again = paperbeaver::app::copy_sealed(&from, &to).unwrap_err();
    assert!(again.contains("already exists"));
    assert!(!d.join("own/paperwork.copying").exists());
}

#[cfg(unix)]
#[test]
fn adopt_copy_refuses_links_and_leaves_nothing_behind() {
    let d = temp("link");
    let from = d.join("from");
    std::fs::create_dir_all(&from).unwrap();
    std::os::unix::fs::symlink("/etc/hosts", from.join("x.sqv")).unwrap();
    let said = paperbeaver::app::copy_sealed(&from, &d.join("to")).unwrap_err();
    assert!(said.contains("is a link"));
    assert!(!d.join("to").exists());
}

#[test]
fn every_listed_action_is_a_command() {
    let d = temp("actions");
    let (_, out, _) = run(&d, true, &["actions", "--json"]);
    let rows: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert!(rows.as_array().unwrap().len() >= 15);
    for r in rows.as_array().unwrap() {
        let name = r["name"].as_str().unwrap();
        let (_, _, err) = run(&d, true, &[name]);
        assert!(!err.contains("no command"), "{name}: {err}");
    }
    assert_eq!(run(&d, true, &["nonsense"]).0, 2);
}

/// A person whose application is in: old open steps are not the next action.
#[test]
fn after_the_application_is_in_the_next_step_is_a_later_one() {
    let d = temp("next");
    let next = || {
        run(&d, true, &["list"])
            .1
            .lines()
            .next()
            .unwrap()
            .to_string()
    };
    assert!(next().contains("next: You have valid permanent resident status"));
    let (code, out, err) = run(&d, true, &["mark", "citizenship", "submit", "done"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        next().contains("next: Wait for the acknowledgement"),
        "{}",
        next()
    );
    let (_, out, _) = run(&d, true, &["show", "citizenship"]);
    assert!(out.contains('✓'), "{out}");
    // A step of a JSON process works the same way.
    run(
        &d,
        true,
        &["mark", "passport", "submit-application", "done"],
    );
    let list = run(&d, true, &["list"]).1;
    let line = list.lines().find(|l| l.contains("passport")).unwrap();
    assert!(line.contains(": 1/15 done"), "{line}");
    assert!(!line.contains("not a renewal"), "{line}");
}

fn stub(dir: &Path, name: &str, body: &str) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let bin = dir.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let f = bin.join(name);
    std::fs::write(&f, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o755)).unwrap();
    bin
}

/// `TMPDIR=/` must not turn a real data folder into a test folder (no Touch ID there).
#[test]
fn a_changed_tmpdir_does_not_make_a_real_folder_a_test_folder() {
    let real = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/not-temp")
        .join(std::process::id().to_string());
    std::fs::create_dir_all(real.join("private")).unwrap();
    for tmp in ["/", "/no-such-folder", real.to_str().unwrap()] {
        let out = Command::new(env!("CARGO_BIN_EXE_paperbeaver"))
            .args(["show", "citizenship"])
            .env("TMPDIR", tmp)
            .env("PAPERBEAVER_ROOT", &real)
            .env("PAPERBEAVER_SETTINGS", real.join("settings.toml"))
            .env("PAPERBEAVER_PRIVATE", real.join("private"))
            .env("PAPERBEAVER_TEST_VAULT_KEY", "ab".repeat(32))
            .args(["--reveal"])
            .output()
            .unwrap();
        let home = Command::new(env!("CARGO_BIN_EXE_paperbeaver"))
            .args(["doctor"])
            .env("TMPDIR", tmp)
            .env("PAPERBEAVER_SETTINGS", real.join("settings.toml"))
            .env("PAPERBEAVER_PRIVATE", real.join("private"))
            .env("PAPERBEAVER_TEST_VAULT_KEY", "ab".repeat(32))
            .output()
            .unwrap();
        assert!(!out.status.success(), "TMPDIR={tmp}");
        let said = String::from_utf8_lossy(&home.stdout).to_string()
            + &String::from_utf8_lossy(&home.stderr);
        assert_ne!(home.status.code(), Some(0), "TMPDIR={tmp}: {said}");
    }
    std::fs::remove_dir_all(real).unwrap();
}

/// A temp folder whose `paperwork` is a link to real files is not a test folder.
#[test]
fn a_temp_folder_that_links_to_real_files_is_not_a_test_folder() {
    let real = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/not-temp-link")
        .join(std::process::id().to_string());
    std::fs::create_dir_all(real.join("paperwork")).unwrap();
    let d = temp("linked");
    std::fs::create_dir_all(d.join("private")).unwrap();
    std::os::unix::fs::symlink(real.join("paperwork"), d.join("private/paperwork")).unwrap();
    let (code, out, err) = run(
        &d,
        true,
        &["mark", "passport", "submit-application", "done"],
    );
    std::fs::remove_dir_all(real).unwrap();
    assert_ne!(code, 0, "{out}{err}");
    assert!(err.contains("test data folder"), "{out}{err}");
}

/// The Keychain item is gone and sealed files exist: no new key may take its place.
#[test]
fn a_missing_key_never_gets_a_new_one_over_sealed_files() {
    let d = temp("lost-key");
    let guide = d.join("private/paperwork/citizenship");
    std::fs::create_dir_all(&guide).unwrap();
    std::fs::write(guide.join("answers.sqv"), b"SQV1 SYNTH").unwrap();
    let log = d.join("written");
    // `find` says "no such item"; `-i` (a write) leaves a trace.
    let bin = stub(
        &d,
        "security",
        &format!(
            "[ \"$1\" = -i ] && {{ touch {}; exit 0; }}\nexit 44",
            log.display()
        ),
    );
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    let out = Command::new(env!("CARGO_BIN_EXE_paperbeaver"))
        .args(["mark", "passport", "submit-application", "done"])
        .env("PATH", path)
        .env("PAPERBEAVER_ROOT", &d)
        .env("PAPERBEAVER_SETTINGS", d.join("settings.toml"))
        .env("PAPERBEAVER_PRIVATE", d.join("private"))
        .env_remove("PAPERBEAVER_TEST_VAULT_KEY")
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(!log.exists(), "a new key was written");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("key is missing"), "{err}");
}

/// cargo reads `.cargo/config.toml` from the folder it starts in, and that file can name a
/// program to run in place of the compiler. The launcher builds from its own folder.
#[test]
fn the_launcher_builds_from_its_own_folder_not_the_callers() {
    let d = temp("launcher");
    let root = d.join("app");
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../bin/paperbeaver");
    for f in [
        "bin",
        "engine/src",
        "engine/processes",
        "engine/assets",
        "evil",
    ] {
        std::fs::create_dir_all(root.join(f)).unwrap();
    }
    std::fs::copy(script, root.join("bin/paperbeaver")).unwrap();
    let seen = d.join("cargo-folder");
    let bin = stub(
        &d,
        "cargo",
        &format!(
            "pwd > '{}'\necho \"$*\" >> '{0}'\nmkdir -p '{out}'\nprintf '#!/bin/sh\\n' > '{out}/paperbeaver'\nchmod 755 '{out}/paperbeaver'",
            seen.display(),
            out = root.join("engine/target/release").display()
        ),
    );
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    let status = Command::new("/bin/bash")
        .arg(root.join("bin/paperbeaver"))
        .arg("list")
        .current_dir(root.join("evil"))
        .env("PATH", path)
        .status()
        .unwrap();
    assert!(status.success());
    let seen = std::fs::read_to_string(&seen).unwrap();
    let (folder, args) = seen.trim().split_once('\n').unwrap();
    assert_eq!(Path::new(folder), root.join("engine"));
    // Named, so a CARGO_TARGET_DIR of the caller cannot leave an old engine running.
    let target = format!("--target-dir {}", root.join("engine/target").display());
    assert!(args.contains(&target), "{args}");
}

/// A copy of the launcher with a fake `cargo` that writes what it saw to `seen`.
fn launcher(name: &str) -> (PathBuf, PathBuf, String) {
    let d = temp(name);
    let root = d.join("app");
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../bin/paperbeaver");
    for f in ["bin", "engine/src", "engine/processes", "engine/assets"] {
        std::fs::create_dir_all(root.join(f)).unwrap();
    }
    std::fs::copy(script, root.join("bin/paperbeaver")).unwrap();
    let bin = stub(
        &d,
        "cargo",
        &format!(
            "echo \"target=${{CARGO_BUILD_TARGET-unset}}\" > '{seen}'\nmkdir -p '{out}'\nprintf '#!/bin/sh\\n' > '{out}/paperbeaver'\nchmod 755 '{out}/paperbeaver'",
            seen = d.join("seen").display(),
            out = root.join("engine/target/release").display()
        ),
    );
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    (root, d.join("seen"), path)
}

/// With it, cargo builds into another folder and the old engine would run.
#[test]
fn the_launcher_clears_the_build_target_of_the_caller() {
    let (root, seen, path) = launcher("launcher-target");
    let status = Command::new("/bin/bash")
        .arg(root.join("bin/paperbeaver"))
        .arg("list")
        .env("PATH", path)
        .env("CARGO_BUILD_TARGET", "wasm32-unknown-unknown")
        .status()
        .unwrap();
    assert!(status.success());
    assert_eq!(std::fs::read_to_string(seen).unwrap(), "target=unset\n");
}

/// With `CDPATH`, `cd` prints the folder it picked, so a relative call got two paths.
#[test]
fn a_relative_call_of_the_launcher_works_with_cdpath() {
    let (root, _, path) = launcher("launcher-cdpath");
    let status = Command::new("/bin/bash")
        .args(["bin/paperbeaver", "list"])
        .current_dir(&root)
        .env("PATH", path)
        .env("CDPATH", root.as_os_str())
        .status()
        .unwrap();
    assert!(status.success());
}

#[test]
fn a_data_setting_that_is_not_text_is_an_error() {
    let d = temp("number");
    std::fs::write(d.join("settings.toml"), "data = 5\n").unwrap();
    let (code, _, err) = run(&d, false, &["list"]);
    assert_eq!(code, 2);
    assert!(err.contains("data"), "{err}");
}

/// A tracker command, too, removes a report page that outlived its 10 minutes.
#[test]
fn any_command_removes_an_old_report_page() {
    let d = temp("old-report");
    let guide = d.join("private/users/sam/paperwork/citizenship");
    std::fs::create_dir_all(&guide).unwrap();
    let page = guide.join("evidence.html");
    std::fs::write(&page, "SYNTH").unwrap();
    let st = Command::new("touch")
        .args(["-t", "202001010000"])
        .arg(&page)
        .status()
        .unwrap();
    assert!(st.success());
    run(&d, true, &["list"]);
    assert!(!page.exists());
}

#[test]
fn adopt_is_refused_when_other_people_have_files_there() {
    let d = temp("others");
    assert!(!paperbeaver::app::other_people(&d));
    std::fs::create_dir_all(d.join("users/sam/paperwork")).unwrap();
    assert!(paperbeaver::app::other_people(&d));
}

/// `adopt` copies into paperbeaver's own private folder. The owner's folders around it
/// keep their mode, whatever their names are.
#[cfg(unix)]
#[test]
fn adopt_copy_changes_no_folder_of_the_owner() {
    use std::os::unix::fs::PermissionsExt;
    let d = temp("modes");
    let around = [
        d.join("paperwork"),
        d.join("paperwork/repo"),
        d.join("paperwork/repo/private"),
    ];
    let (from, to) = (d.join("from"), around[2].join("paperwork"));
    std::fs::create_dir_all(from.join("files")).unwrap();
    std::fs::write(from.join("files/a.sqv"), b"CANARY-A").unwrap();
    std::fs::create_dir_all(&around[2]).unwrap();
    for f in &around {
        std::fs::set_permissions(f, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    assert_eq!(paperbeaver::app::copy_sealed(&from, &to), Ok(1));
    let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
    assert_eq!(around.clone().map(|f| mode(&f)), [0o755; 3]);
    assert_eq!([mode(&to), mode(&to.join("files"))], [0o700; 2]);
}

/// A bare file name has an empty folder before it: that is the folder the command runs in.
#[test]
fn put_to_a_bare_file_name_says_that_it_wrote_it() {
    let root = temp("bare");
    for under in ["out", "private/sub"] {
        let cwd = root.join(under);
        std::fs::create_dir_all(&cwd).unwrap();
        // The second write keeps a version of the first.
        for city in ["Toronto", "Halifax"] {
            std::fs::write(cwd.join("typed.toml"), format!("city = \"{city}\"\n")).unwrap();
            let out = Command::new(env!("CARGO_BIN_EXE_paperbeaver"))
                .current_dir(&cwd)
                .args(["citizenship", "put", "typed.toml", "--answers", "d.sqv"])
                .env("PAPERBEAVER_ROOT", &root)
                .env("PAPERBEAVER_SETTINGS", root.join("settings.toml"))
                .env("PAPERBEAVER_PRIVATE", root.join("private"))
                .env("PAPERBEAVER_TEST_VAULT_KEY", "ab".repeat(32))
                .output()
                .unwrap();
            let said = String::from_utf8_lossy(&out.stdout) + String::from_utf8_lossy(&out.stderr);
            assert!(out.status.success(), "{under} {city}: {said}");
            assert!(said.contains("put: city"), "{under} {city}: {said}");
        }
    }
}
