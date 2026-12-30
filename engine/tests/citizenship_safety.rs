//! What an agent can learn about ID numbers without the owner, and what `report` leaves on
//! disk. Synthetic data, a test key and a temp home only: no real prompt can show.
use chrono::NaiveDate;
use paperbeaver::paperwork::citizenship::{draft as D, judge};
use paperbeaver::paperwork::cli::Owner;
use paperbeaver::paperwork::presence;
use serde_json::{Value, json};
use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::OnceLock;
use std::time::{Duration, SystemTime};

const TODAY: &str = "2026-11-07";
const SIN: &str = "046454286";
const UCI: &str = "0000000042";
const PASSNO: &str = "X0CANARY";
const PR_CARD: &str = "PERMANENT RESIDENT CARD\nUCI: 0000-000042\n";
static HOME: OnceLock<PathBuf> = OnceLock::new();

fn env() -> PathBuf {
    HOME.get_or_init(|| {
        let tmp = std::env::temp_dir().join(format!("paperbeaver-safe-{}", std::process::id()));
        let home = tmp.join("home");
        std::fs::create_dir_all(&home).unwrap();
        // SAFETY: set once, before any test reads them.
        unsafe {
            std::env::set_var("TMPDIR", &tmp);
            std::env::set_var("PAPERBEAVER_PRIVATE", &home);
            std::env::set_var("PAPERBEAVER_TEST_VAULT_KEY", "ab".repeat(32));
        }
        home
    })
    .clone()
}
fn user(tag: &str) -> PathBuf {
    let d = env().join("users").join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}
fn run(u: &Path, args: &[&str]) -> Result<(String, i32), String> {
    let a: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    judge::run(&a, u, NaiveDate::parse_from_str(TODAY, "%Y-%m-%d").unwrap())
}
fn scratch(name: &str, text: &str) -> String {
    let f = env().join(name);
    std::fs::write(&f, text).unwrap();
    f.display().to_string()
}
fn draft(u: &Path, v: Value) {
    D::write_answers(&D::answers_file(u), v.as_object().unwrap()).unwrap();
}
fn read(u: &Path) -> serde_json::Map<String, Value> {
    D::read_answers(&D::answers_file(u)).unwrap()
}
/// The mark an older version stored: an unkeyed FNV-1a of the value.
fn old_mark(v: &Value) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in serde_json::to_string(v).unwrap().bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")[..12].to_string()
}
fn collect_card(u: &Path, tag: &str) -> String {
    let f = scratch(&format!("{tag}-pr-card.txt"), PR_CARD);
    run(u, &["collect", "pr-card", &f]).unwrap().0
}

#[test]
fn show_prints_no_mark_of_a_collected_number() {
    let u = user("marks-shown");
    collect_card(&u, "marks-shown");
    let mark = read(&u)["_marks"]["uci"].as_str().unwrap().to_string();
    let (o, _) = run(&u, &["show"]).unwrap();
    assert!(!o.contains("_marks") && !o.contains(&mark), "{o}");
}

#[test]
fn a_stored_mark_cannot_be_guessed_without_the_key() {
    let u = user("marks-keyed");
    collect_card(&u, "marks-keyed");
    let a = read(&u);
    assert_ne!(a["_marks"]["uci"], json!(old_mark(&a["uci"])));
}

#[test]
fn an_old_mark_is_accepted_once() {
    let u = user("marks-old");
    draft(
        &u,
        json!({
            "uci": "1111111111",
            "city": "Mine",
            "_sources": {"uci": "pr-card", "city": "leases"},
            "_marks": {"uci": old_mark(&json!("1111111111")), "city": old_mark(&json!("Theirs"))},
        }),
    );
    let o = collect_card(&u, "marks-old");
    assert!(!o.contains("kept yours: uci"), "{o}");
    let a = read(&u);
    assert_eq!(a["uci"], json!(UCI));
    // No unkeyed mark stays, also for a value the owner edited: that one stays the owner's.
    assert_ne!(a["_marks"]["city"], json!(old_mark(&json!("Theirs"))));
    let f = scratch(
        "marks-old-leases.csv",
        "from,to,address,city,country\n2026-01-01,present,1 Example Street,Toronto,Canada\n",
    );
    run(&u, &["collect", "leases", &f]).unwrap();
    assert_eq!(read(&u)["city"], json!("Mine"));
}

/// A draft an older version could hold: numbers under keys and shapes nothing expects.
fn odd_draft(u: &Path) {
    draft(
        u,
        json!({
            "uci": UCI,
            "ids": ["pr-card", SIN],
            "birth_date": SIN,
            "trips": [{"left": SIN, "returned": "2026-01-02", "country": "Freedonia"}],
            "addresses": [{"from": SIN, "to": "present"}],
            "taxes": {"SIN": SIN},
            "passports": {"number": PASSNO},
            "my_sin": SIN,
            "_secret": SIN,
            "_proofs": {"uci": [{"image": "a.png", "note": SIN, "source": SIN, "url": SIN}]},
        }),
    );
}

#[test]
fn show_hides_what_it_does_not_know() {
    let u = user("odd-show");
    odd_draft(&u);
    let (o, _) = run(&u, &["show"]).unwrap();
    for secret in [SIN, PASSNO, UCI, "my_sin", "_secret"] {
        assert!(!o.contains(secret), "{secret} in: {o}");
    }
}

#[test]
fn the_judges_never_repeat_an_odd_value() {
    let u = user("odd-judge");
    odd_draft(&u);
    for args in [&["answers"][..], &["status"], &["status", "--json"]] {
        let (o, _) = run(&u, args).unwrap();
        for secret in [SIN, PASSNO, UCI] {
            assert!(!o.contains(secret), "{args:?}: {secret} in: {o}");
        }
    }
}

/// A refused scratch file is the owner's only copy of what they typed: it stays, private.
fn assert_kept(f: &str, e: &str, text: &str) {
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(std::fs::read_to_string(f).expect("the file is gone"), text);
    let mode = std::fs::metadata(f).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600, "{f}");
    let kept =
        format!("The file is still at {f} (mode 600). Fix it and run `put` again, or delete it.");
    assert!(e.ends_with(&kept), "{e}");
}

#[test]
fn put_keeps_the_scratch_file_when_the_vault_cannot_open() {
    let u = user("put-locked");
    let draft = D::answers_file(&u);
    std::fs::create_dir_all(draft.parent().unwrap()).unwrap();
    std::fs::write(&draft, b"SQV1 SYNTH").unwrap();
    let text = format!("uci = \"{UCI}\"");
    let f = scratch("put-locked.toml", &text);
    let e = run(&u, &["put", &f]).unwrap_err();
    assert!(!e.contains(UCI), "{e}");
    assert_kept(&f, &e, &text);
}

#[test]
fn a_draft_with_dropped_noted_and_unread_keys_shows_none_and_takes_a_put() {
    let u = user("put-private-keys");
    draft(
        &u,
        json!({"_dropped": {"uci": UCI}, "_noted": [SIN], "_unread": PASSNO}),
    );
    let (o, _) = run(&u, &["show"]).unwrap();
    for secret in ["_dropped", "_noted", "_unread", SIN, PASSNO, UCI] {
        assert!(!o.contains(secret), "{secret} in: {o}");
    }
    let f = scratch("put-private-keys.toml", "[taxes]\ncra_consent = true");
    run(&u, &["put", &f]).unwrap();
    assert_eq!(read(&u)["taxes"]["cra_consent"], json!(true));
    assert!(!Path::new(&f).exists());
}

#[test]
fn status_prints_no_odd_source_word() {
    let u = user("odd-source");
    draft(&u, json!({"uci": UCI, "_sources": {"uci": SIN}}));
    for args in [&["status"][..], &["status", "--json"]] {
        let (o, _) = run(&u, args).unwrap();
        assert!(!o.contains(SIN), "{args:?}: {o}");
    }
}

#[test]
fn put_refuses_a_folder_and_leaves_its_mode() {
    use std::os::unix::fs::PermissionsExt;
    let u = user("put-folder");
    let d = std::path::PathBuf::from(scratch("put-folder.toml", "")).with_extension("d");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o755)).unwrap();
    let e = run(&u, &["put", d.to_str().unwrap()]).unwrap_err();
    assert!(e.contains("not a file"), "{e}");
    let mode = std::fs::metadata(&d).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o755);
}

#[test]
fn put_through_a_link_removes_the_real_file_too() {
    let u = user("put-link");
    let real = scratch("put-link-real.toml", &format!("uci = \"{UCI}\""));
    let link = Path::new(&real).with_file_name("put-link.toml");
    let _ = std::fs::remove_file(&link);
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let (_, code) = run(&u, &["put", link.to_str().unwrap()]).unwrap();
    assert_eq!(code, 0);
    assert!(
        !Path::new(&real).exists(),
        "the plain ID number is still there"
    );
    assert!(link.symlink_metadata().is_err(), "the link is still there");
}

#[test]
fn put_says_when_it_cannot_delete_the_scratch_file() {
    use std::os::unix::fs::PermissionsExt;
    let u = user("put-stuck");
    let d = std::path::PathBuf::from(scratch("put-stuck.toml", "")).with_extension("d");
    std::fs::create_dir_all(&d).unwrap();
    let f = d.join("answers.toml");
    std::fs::write(&f, format!("uci = \"{UCI}\"")).unwrap();
    std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o500)).unwrap();
    let (o, code) = run(&u, &["put", f.to_str().unwrap()]).unwrap();
    std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(code, 1, "{o}");
    assert!(
        o.contains("put: uci") && o.contains("Delete it yourself"),
        "{o}"
    );
    assert!(o.contains(f.to_str().unwrap()) && !o.contains(UCI), "{o}");
    assert_eq!(read(&u)["uci"], json!(UCI));
}

#[test]
fn put_keeps_the_link_and_names_the_real_file_that_stays() {
    use std::os::unix::fs::PermissionsExt;
    let u = user("put-link-stuck");
    let d = std::path::PathBuf::from(scratch("put-link-stuck.toml", "")).with_extension("d");
    std::fs::create_dir_all(&d).unwrap();
    let real = d.join("real-answers.toml");
    std::fs::write(&real, format!("uci = \"{UCI}\"")).unwrap();
    let link = d.with_file_name("put-link-stuck-link.toml");
    let _ = std::fs::remove_file(&link);
    std::os::unix::fs::symlink(&real, &link).unwrap();
    std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o500)).unwrap();
    let (o, code) = run(&u, &["put", link.to_str().unwrap()]).unwrap();
    std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(code, 1, "{o}");
    assert!(link.symlink_metadata().is_ok(), "the link is gone: {o}");
    assert!(o.contains("real-answers.toml"), "{o}");
}

/// macOS shows one folder under two paths.
#[cfg(target_os = "macos")]
#[test]
fn put_refuses_the_citizenship_folder_under_its_other_spelling() {
    let u = user("put-firmlink");
    let dir = D::answers_file(&u).parent().unwrap().to_path_buf();
    std::fs::create_dir_all(&dir).unwrap();
    let plain = dir.join("plain.toml");
    std::fs::write(&plain, format!("uci = \"{UCI}\"")).unwrap();
    let other = Path::new("/System/Volumes/Data").join(
        std::fs::canonicalize(&plain)
            .unwrap()
            .strip_prefix("/")
            .unwrap(),
    );
    assert!(other.exists(), "{other:?}");
    let r = run(&u, &["put", other.to_str().unwrap()]);
    assert!(
        r.as_ref().is_err_and(|e| e.contains("citizenship folder")),
        "{r:?}"
    );
    assert!(plain.exists(), "the file was deleted");
}

#[test]
fn put_says_a_link_to_a_sealed_copy_is_already_sealed() {
    let u = user("put-sealed-link");
    let copy = scratch("put-sealed-copy.sqv", "sealed bytes");
    let link = Path::new(&copy).with_file_name("put-sealed-link.toml");
    let _ = std::fs::remove_file(&link);
    std::os::unix::fs::symlink(&copy, &link).unwrap();
    let e = run(&u, &["put", link.to_str().unwrap()]).unwrap_err();
    assert!(e.contains("already sealed"), "{e}");
    assert!(!e.contains("delete it"), "{e}");
    assert!(link.exists() && Path::new(&copy).exists());
}

#[test]
fn put_refuses_unknown_keys_and_wrong_shapes_without_the_value() {
    let u = user("put-odd");
    for (i, text) in [
        format!("my_sin = \"{SIN}\""),
        format!("\"{SIN}\" = \"x\""),
        format!("[taxes]\nSIN = \"{SIN}\""),
        format!("[passports]\nnumber = \"{PASSNO}\""),
        format!("ids = [\"pr-card\", \"{SIN}\"]"),
        format!("name = \"{SIN}\""),
        "uci = \"(hidden: an ID number)\"".to_string(),
        format!("{SIN} = 1\n{SIN} = 2"),
    ]
    .iter()
    .enumerate()
    {
        let f = scratch(&format!("put-odd-{i}.toml"), text);
        let e = run(&u, &["put", &f]).expect_err(text);
        assert!(!e.contains(SIN) && !e.contains(PASSNO), "{text}: {e}");
        assert_kept(&f, &e, text);
    }
    assert!(!D::answers_file(&u).exists(), "a refused put wrote a draft");
}

#[test]
fn a_draft_with_an_odd_key_still_takes_a_put() {
    let u = user("put-over-odd");
    odd_draft(&u);
    let f = scratch("put-over-odd.toml", "[taxes]\ncra_consent = true");
    run(&u, &["put", &f]).unwrap();
    assert_eq!(read(&u)["taxes"]["cra_consent"], json!(true));
}

#[test]
fn screen_takes_one_value_per_id_number() {
    let u = user("screen-guess");
    draft(&u, json!({"uci": UCI, "taxes": {"sin": SIN}}));
    let fields = json!({"fields": [
        {"label": "UCI", "value": "0000000041"},
        {"label": "Client ID", "value": UCI},
        {"label": "SIN", "value": SIN},
        {"label": "Social Insurance Number", "value": "046 454 286"},
    ]});
    let f = scratch("guess.json", &fields.to_string());
    let (o, code) = run(&u, &["screen", &f, "--json"]).unwrap();
    let r: Vec<Value> = serde_json::from_str(&o).unwrap();
    let level: Vec<&str> = r.iter().map(|x| x["level"].as_str().unwrap()).collect();
    // Two guesses for the UCI: neither is compared. The SIN typed twice is one value.
    assert_eq!(level, ["MISMATCH", "MISMATCH", "MATCH", "MATCH"], "{o}");
    assert_eq!(r[0]["msg"], r[1]["msg"]);
    assert_eq!(code, 1);
}

#[test]
fn a_report_that_fails_leaves_no_plain_file() {
    let u = user("report-fails");
    draft(&u, json!({"uci": UCI}));
    let dir = D::citizenship_dir(&u);
    std::fs::create_dir_all(dir.join("evidence.html").join("in-the-way")).unwrap();
    run(&u, &["report"]).unwrap_err();
    let left: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
        .filter(|n| n.ends_with(".tmp"))
        .collect();
    assert!(left.is_empty(), "{left:?}");
}

#[test]
fn the_next_command_removes_an_old_temp_page() {
    let u = user("report-old-tmp");
    let dir = D::citizenship_dir(&u);
    std::fs::create_dir_all(&dir).unwrap();
    let tmp = dir.join("evidence.123.tmp");
    std::fs::write(&tmp, SIN).unwrap();
    let old = SystemTime::now() - Duration::from_secs(3600);
    std::fs::File::options()
        .write(true)
        .open(&tmp)
        .unwrap()
        .set_modified(old)
        .unwrap();
    run(&u, &["status"]).unwrap();
    assert!(!tmp.exists());
}

#[test]
fn with_no_draft_the_owner_is_not_asked() {
    let u = user("no-draft");
    let asked = Rc::new(Cell::new(0));
    let count = asked.clone();
    presence::replace(Some(Box::new(move |_| {
        count.set(count.get() + 1);
        true
    })));
    let mut typed = |_: &str| None;
    let mut owner = Owner {
        terminal: true,
        ask: &mut typed,
    };
    let today = NaiveDate::parse_from_str(TODAY, "%Y-%m-%d").unwrap();
    let show = judge::run_as(&["show".into(), "--reveal".into()], &u, today, &mut owner);
    let report = judge::run_as(&["report".into()], &u, today, &mut owner);
    presence::replace(None);
    assert!(show.is_err() && report.is_err());
    assert_eq!(asked.get(), 0);
}

/// The binary with its own environment, for what a test cannot change in its own process.
fn binary(home: &Path, vars: &[(&str, &str)], args: &[&str]) -> String {
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_paperbeaver"))
        .env_clear()
        .env("PAPERBEAVER_PRIVATE", home)
        .env("PAPERBEAVER_SETTINGS", home.join("settings"))
        .env("PAPERBEAVER_TEST_VAULT_KEY", "ab".repeat(32))
        .env("HOME", home)
        .envs(vars.iter().copied())
        .arg("citizenship")
        .args(args)
        .output()
        .unwrap();
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}
fn binary_home(tag: &str) -> PathBuf {
    let home = user(tag).join("binary-home");
    std::fs::create_dir_all(&home).unwrap();
    let f = scratch(&format!("{tag}.toml"), "city = \"Toronto\"");
    let o = binary(&home, &[], &["put", &f]);
    assert!(o.contains("put: city"), "{o}");
    home
}

#[test]
fn the_page_never_lives_longer_than_10_minutes() {
    let home = binary_home("ttl-cap");
    let o = binary(
        &home,
        &[("PAPERBEAVER_EVIDENCE_TTL_SECS", "86400")],
        &["report"],
    );
    assert!(o.contains("within 10 minutes"), "{o}");
}

#[cfg(unix)]
#[test]
fn the_page_is_removed_with_no_sh_on_path() {
    let home = binary_home("no-path");
    let vars = [("PATH", ""), ("PAPERBEAVER_EVIDENCE_TTL_SECS", "1")];
    let o = binary(&home, &vars, &["report"]);
    let page = home.join("paperwork/citizenship/evidence.html");
    assert!(o.contains("report: "), "{o}");
    for _ in 0..100 {
        if !page.exists() {
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    panic!("the page stayed");
}
