//! `sources --live` as a script sees it: the real binary, with a fake `curl`
//! first on PATH so no test needs the network.
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

/// Runs `sources --live`. `fee` is what the fake curl does for the fee page;
/// every other page answers 200 with no text (a MANUAL row).
fn live(name: &str, fee: &str) -> (Option<i32>, String) {
    let dir = std::env::temp_dir().join(format!("paperbeaver-src-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let curl = dir.join("curl");
    let script = format!(
        "#!/bin/sh\ncfg=$(cat)\ncase \"$cfg\" in *fees/fees.asp*) {fee} ;; esac\nprintf '\\n200\\n' >&2\n"
    );
    std::fs::write(&curl, script).unwrap();
    std::fs::set_permissions(&curl, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:{}", dir.display(), std::env::var("PATH").unwrap());
    let out = Command::new(env!("CARGO_BIN_EXE_paperbeaver"))
        .args(["sources", "--live"])
        .env("PATH", path)
        .env("PAPERBEAVER_PRIVATE", dir.join("private"))
        .env("PAPERBEAVER_SETTINGS", dir.join("settings"))
        .env("FAKE_DIR", &dir)
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// True when a row (not the closing advice) has this status.
fn row(said: &str, status: &str) -> bool {
    said.lines().any(|l| l.starts_with(status))
}

const DOWN: &str = "echo 'curl: (7) refused' >&2; exit 7";

#[test]
fn every_page_read_exits_0() {
    let (code, said) = live("up", ":");
    assert_eq!(code, Some(0), "{said}");
    assert!(!row(&said, "UNREACHABLE"), "{said}");
}

#[test]
fn an_unreachable_page_exits_3() {
    let (code, said) = live("down", DOWN);
    assert!(row(&said, "UNREACHABLE"), "{said}");
    assert_eq!(code, Some(3), "{said}");
}

#[test]
fn a_short_outage_is_retried_once() {
    let once = format!("if [ ! -e \"$FAKE_DIR/seen\" ]; then : > \"$FAKE_DIR/seen\"; {DOWN}; fi");
    let (code, said) = live("blip", &once);
    assert!(!row(&said, "UNREACHABLE"), "{said}");
    assert_eq!(code, Some(0), "{said}");
}

#[test]
fn a_changed_page_exits_1_even_with_an_unreachable_one() {
    // The fee page is down; the pay page answers with text that lost its quote.
    let both = format!("{DOWN} ;; *fees/pay.asp*) echo 'another page'");
    let (code, said) = live("both", &both);
    assert!(row(&said, "UNREACHABLE"), "{said}");
    assert!(row(&said, "CHANGED"), "{said}");
    assert_eq!(code, Some(1), "{said}");
}
