//! `sources --live` as a script sees it: the real binary, with a fake `curl`
//! first on PATH so no test needs the network.
use paperbeaver::paperwork::facts;
use std::collections::BTreeMap;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

struct Run {
    code: Option<i32>,
    said: String,
    /// Pages the fake curl was asked for, one URL per call.
    calls: Vec<String>,
}

/// Every cited page and the quotes it must hold.
fn cited() -> BTreeMap<&'static str, Vec<&'static str>> {
    let mut all: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for p in facts::processes() {
        let items = p.steps.iter().flat_map(|s| s.items.iter());
        for s in items.flat_map(|i| i.sources.iter()).chain(&p.rules.sources) {
            all.entry(s.url).or_default().push(s.quote);
        }
    }
    all
}

/// Runs `sources --live`. Each page answers 200 with its own cited quotes, and
/// the PDF with `%PDF`. `arms` are shell `case` arms that win over that.
fn live(name: &str, arms: &str) -> Run {
    let dir = std::env::temp_dir().join(format!("paperbeaver-src-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut served = String::new();
    for (i, (url, quotes)) in cited().into_iter().enumerate() {
        let body = if url.ends_with(".pdf") {
            "%PDF-1.7".to_string()
        } else {
            let text = quotes.join(" </p><p> ");
            format!("<p>{}</p>", text.replace('&', "&amp;"))
        };
        std::fs::write(dir.join(format!("page{i}")), body).unwrap();
        served += &format!("*'\"{url}\"'*) cat \"$FAKE_DIR/page{i}\" ;;\n");
    }
    let curl = dir.join("curl");
    let script = format!(
        "#!/bin/sh\ncfg=$(cat)\nprintf '%s\\n' \"$cfg\" | grep '^url' >> \"$FAKE_DIR/calls\"\ncase \"$cfg\" in\n{arms}\n{served}esac\nprintf '\\n200\\n' >&2\n"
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
    let calls = std::fs::read_to_string(dir.join("calls")).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&dir);
    Run {
        code: out.status.code(),
        said: String::from_utf8_lossy(&out.stdout).into_owned(),
        calls: calls.lines().map(str::to_string).collect(),
    }
}

/// Statuses of the rows (not the closing advice) for addresses holding `part`.
fn statuses<'a>(said: &'a str, part: &str) -> Vec<&'a str> {
    said.lines()
        .filter(|l| l.contains(" https://") && l.contains(part))
        .filter_map(|l| l.split_whitespace().next())
        .collect()
}

const DOWN: &str = "echo 'curl: (7) refused' >&2; exit 7";

#[test]
fn real_quotes_exit_0_and_only_the_pdf_is_manual() {
    let r = live("up", "");
    assert_eq!(r.code, Some(0), "{}", r.said);
    for status in statuses(&r.said, "") {
        assert!(status == "OK" || status == "MANUAL", "{}", r.said);
    }
    assert!(statuses(&r.said, ".pdf").iter().all(|s| *s == "MANUAL"));
    assert!(!statuses(&r.said, ".asp").contains(&"MANUAL"));
}

#[test]
fn a_blank_page_is_unreachable() {
    let r = live("blank", "*) : ;;");
    let all = statuses(&r.said, "");
    assert!(all.iter().all(|s| *s == "UNREACHABLE"), "{}", r.said);
    assert_eq!(r.code, Some(3), "{}", r.said);
}

#[test]
fn a_web_page_at_a_pdf_address_is_unreachable() {
    let r = live("notpdf", "*.pdf*) echo '<h1>Not found</h1>' ;;");
    assert_eq!(statuses(&r.said, ".pdf")[0], "UNREACHABLE", "{}", r.said);
    assert_eq!(r.code, Some(3), "{}", r.said);
}

#[test]
fn an_unreachable_page_exits_3() {
    let r = live("down", &format!("*fees/fees.asp*) {DOWN} ;;"));
    assert_eq!(statuses(&r.said, "fees/fees.asp")[0], "UNREACHABLE");
    assert_eq!(r.code, Some(3), "{}", r.said);
}

#[test]
fn a_short_outage_is_retried_once() {
    let fee: String = cited()
        .iter()
        .filter(|(u, _)| u.contains("fees/fees.asp"))
        .flat_map(|(_, q)| q.iter().map(|q| format!("{q} ")))
        .collect();
    let arms = format!(
        "*fees/fees.asp*) if [ ! -e \"$FAKE_DIR/seen\" ]; then : > \"$FAKE_DIR/seen\"; {DOWN}; fi; echo '{fee}' ;;"
    );
    let r = live("blip", &arms);
    assert!(
        statuses(&r.said, "fees/fees.asp")
            .iter()
            .all(|s| *s == "OK")
    );
    assert_eq!(r.code, Some(0), "{}", r.said);
}

#[test]
fn a_changed_page_exits_1_even_with_an_unreachable_one() {
    // The fee page is down; the pay page answers with text that lost its quote.
    let arms = format!("*fees/fees.asp*) {DOWN} ;;\n*fees/pay.asp*) echo 'another page' ;;");
    let r = live("both", &arms);
    assert_eq!(statuses(&r.said, "fees/fees.asp")[0], "UNREACHABLE");
    assert_eq!(statuses(&r.said, "fees/pay.asp")[0], "CHANGED");
    assert_eq!(r.code, Some(1), "{}", r.said);
}

#[test]
fn a_host_that_failed_twice_in_a_row_is_left_alone() {
    let r = live("dead", &format!("*) {DOWN} ;;"));
    let all = statuses(&r.said, "");
    assert!(all.len() >= cited().len(), "{}", r.said);
    assert!(all.iter().all(|s| *s == "UNREACHABLE"), "{}", r.said);
    let mut hosts: BTreeMap<String, usize> = BTreeMap::new();
    for call in &r.calls {
        *hosts
            .entry(call.split('/').nth(2).unwrap().into())
            .or_default() += 1;
    }
    // Two pages, each with its one retry.
    assert!(hosts.values().all(|n| *n <= 4), "{hosts:?}");
    assert_eq!(r.code, Some(3), "{}", r.said);
}
