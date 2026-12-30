//! Lease and LinkedIn files (issue #35): every row of a file is saved or named, and `answers`
//! is not ready while a named row is open. Each random row carries what must happen to it,
//! decided here from how the row was made, never by asking the reader. Synthetic data only.
use chrono::NaiveDate;
use paperbeaver::paperwork::citizenship::{answers as A, draft as D, judge};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const TODAY: &str = "2026-11-07";
static HOME: OnceLock<PathBuf> = OnceLock::new();

fn env() -> PathBuf {
    HOME.get_or_init(|| {
        let tmp = std::env::temp_dir().join(format!("paperbeaver-rows-{}", std::process::id()));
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
fn run(u: &Path, args: &[&str]) -> (String, i32) {
    let a: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    let today = NaiveDate::parse_from_str(TODAY, "%Y-%m-%d").unwrap();
    judge::run(&a, u, today).unwrap_or_else(|e| panic!("{args:?}: {e}"))
}
/// `answers`, also when the collect saved nothing and there is no draft.
fn answers(u: &Path) -> (String, i32) {
    let today = NaiveDate::parse_from_str(TODAY, "%Y-%m-%d").unwrap();
    judge::run(&["answers".to_string()], u, today).unwrap_or_else(|e| (e, 1))
}
fn collect(u: &Path, kind: &str, files: &[(&str, &str)]) -> String {
    let dir = u.join("src");
    std::fs::create_dir_all(&dir).unwrap();
    let mut args = vec!["collect".to_string(), kind.to_string()];
    for (name, text) in files {
        std::fs::write(dir.join(name), text).unwrap();
        args.push(dir.join(name).to_string_lossy().to_string());
    }
    try_run(u, &args)
}
fn put(u: &Path, toml: &str) {
    let f = u.join("put.toml");
    std::fs::write(&f, toml).unwrap();
    run(u, &["put", f.to_str().unwrap()]);
}
fn draft(u: &Path) -> A::Answers {
    D::read_answers(&D::answers_file(u)).unwrap_or_default()
}
/// The rows of `file` that `text` names.
fn named(text: &str, file: &str) -> Vec<usize> {
    let mark = format!("{file} row ");
    let mut out: Vec<usize> = text
        .match_indices(&mark)
        .filter_map(|(i, _)| {
            let rest = &text[i + mark.len()..];
            rest.split(|c: char| !c.is_ascii_digit())
                .next()?
                .parse()
                .ok()
        })
        .collect();
    out.sort();
    out.dedup();
    out
}

// ---- the generator ----

struct Rng(u64);
impl Rng {
    fn n(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
    fn chance(&mut self, one_in: u64) -> bool {
        self.n(one_in) == 0
    }
}

const EN: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const FR: [&str; 12] = [
    "janvier",
    "février",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "août",
    "septembre",
    "octobre",
    "novembre",
    "décembre",
];

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Lease,
    Position,
    Education,
}

/// One date cell: the text, and the day it must be read as, or None when it must be named.
fn date(r: &mut Rng, kind: Kind, year: u64, end: bool) -> (String, Option<String>) {
    let (m, d) = (1 + r.n(12) as usize, 10 + r.n(18));
    let (en, fr) = (EN[m - 1], FR[m - 1]);
    let full = format!("{year}-{m:02}-{d:02}");
    let last = NaiveDate::from_ymd_opt(year as i32 + (m / 12) as i32, (m % 12) as u32 + 1, 1)
        .and_then(|x| x.pred_opt())
        .unwrap()
        .to_string();
    let month = if end {
        last
    } else {
        format!("{year}-{m:02}-01")
    };
    let whole_year = format!("{year}-{}", if end { "12-31" } else { "01-01" });
    // A lease day must be whole. The LinkedIn export writes months and years.
    let part = |v: String| (kind != Kind::Lease).then_some(v);
    match r.n(26) {
        // Two digits for the year: the century would be a guess.
        24 => (format!("{d} {} {}", &en[..3], year % 100), None),
        25 => (format!("{m}/{d}/{}", year % 100), None),
        0 => (format!("{m:02}/{year}"), None),
        1 => (format!("{d}/{m:02}/{year}"), None),
        2 => (format!("{m:02}/{d}/{year}"), None),
        3 => (format!("{d} {fr} {year}"), None),
        4 => (format!("{fr} {year}"), None),
        5 => ("Sept 2022".into(), None),
        6 => (format!("{year}{m:02}{d}"), None),
        7 => (format!("{d}.{m:02}.{year}"), None),
        8 => (format!("{year}-{m:02}-{d:02} approx"), None),
        9 => (format!("{}-{m:02}", year % 100), None),
        10 => (format!("{year}/{m:02}/{d}"), Some(full)),
        11 => (format!("\"{en} {d}, {year}\""), Some(full)),
        12 => (format!("{d} {} {year}", &en[..3]), Some(full)),
        13 => (format!("{en} {year}"), part(month)),
        14 => (format!("{} {year}", &en[..3]), part(month)),
        15 => (format!("{year}-{m:02}"), part(month)),
        16 => (format!("{year}"), part(whole_year)),
        _ => (full.clone(), Some(full)),
    }
}

/// The end cell, with the words for "still there".
fn end(r: &mut Rng, kind: Kind, year: u64) -> (String, Option<String>) {
    match r.n(10) {
        // An empty end is the export's way to write a job of today, and nothing else.
        0 => (
            String::new(),
            (kind == Kind::Position).then(|| "present".into()),
        ),
        1 => (
            ["present", "Present", "PRESENT"][r.n(3) as usize].into(),
            Some("present".into()),
        ),
        2 => (
            [
                "now",
                "current",
                "ongoing",
                "présent",
                "actuel",
                "à ce jour",
                "heute",
                "настоящее время",
                "not present",
                "presently",
                "-",
                "?",
            ][r.n(12) as usize]
                .into(),
            None,
        ),
        _ => date(r, kind, year, true),
    }
}

/// What a row must become: saved with these days, or named.
type Want = Option<(String, String)>;

struct File {
    text: String,
    /// (row number in the file, the row's own marker, what it must become)
    rows: Vec<(usize, String, Want)>,
}

fn file(r: &mut Rng, kind: Kind) -> File {
    let mut head: Vec<&str> = match kind {
        Kind::Lease => vec!["from", "to", "address", "city", "country", "postal_code"],
        Kind::Position => vec![
            "Company Name",
            "Title",
            "Description",
            "Location",
            "Started On",
            "Finished On",
        ],
        Kind::Education => vec![
            "School Name",
            "Start Date",
            "End Date",
            "Notes",
            "Degree Name",
            "Activities",
        ],
    };
    let (start_col, end_col, mark_col) = match kind {
        Kind::Lease => ("from", "to", "address"),
        Kind::Position => ("Started On", "Finished On", "Title"),
        Kind::Education => ("Start Date", "End Date", "Degree Name"),
    };
    if r.chance(6) {
        head.push("Reference");
    }
    // A header the reader does not know, or none: then every line is named.
    let odd = r.n(14);
    let unknown = odd == 0;
    let headless = odd == 1;
    // Two columns of one name, or a stray quote in the header: no column can be trusted.
    let doubled = odd == 2;
    let quoted = odd == 3;
    if doubled {
        head.push(start_col);
    }
    let mut lines: Vec<String> = vec![];
    let mut rows = vec![];
    // A title above the column names is a line too: it is named.
    let titled = !headless && r.chance(12);
    if titled {
        lines.push("My homes".into());
    }
    if !headless {
        let shown: Vec<&str> = head
            .iter()
            .map(|h| {
                if unknown && *h == end_col {
                    "Until"
                } else {
                    *h
                }
            })
            .collect();
        let mut shown = shown.join(",");
        if quoted {
            shown.push_str(",Ex\"tr\"a");
        }
        lines.push(shown);
    }
    for i in 0..1 + r.n(5) {
        if r.chance(8) && !lines.is_empty() {
            lines.push(if r.chance(2) {
                String::new()
            } else {
                ",".repeat(head.len() - 1)
            });
        }
        let year = 2000 + r.n(20);
        let (from, from_day) = date(r, kind, year, false);
        let later = year + 1 + r.n(3);
        let (to, to_day) = end(r, kind, later);
        let swapped = r.chance(10);
        let mut want = from_day.zip(to_day);
        // Swapped: an end before its start, or "present" as a start, is never a readable row.
        let (from, to) = if swapped {
            want = None;
            (to, from)
        } else {
            (from, to)
        };
        let marker = format!("M{i}");
        let mut cells: Vec<String> = head
            .iter()
            .map(|h| match *h {
                x if x == start_col => from.clone(),
                x if x == end_col => to.clone(),
                x if x == mark_col => marker.clone(),
                "country" => "Freedonia".into(),
                "Company Name" | "School Name" => "Example".into(),
                _ => String::new(),
            })
            .collect();
        let at = |name: &str| head.iter().position(|h| *h == name);
        match r.n(18) {
            // A stray quote: the cells of this row are in doubt.
            16 => {
                if let Some(i) = at("city").or(at("Company Name")).or(at("School Name")) {
                    cells[i] = "5\"x\"y".into();
                    want = None;
                }
            }
            // Quoted commas are one cell.
            0 => {
                if let Some(i) = at("city").or(at("Company Name")).or(at("School Name")) {
                    cells[i] = "\"1 Example Street, Apt 2\"".into();
                }
            }
            // A line break inside a cell: free text may hold one, any other cell may not.
            1 => {
                if let Some(i) = at("Description").or(at("Notes")) {
                    cells[i] = "\"first line\nsecond, line\"".into();
                } else if let Some(i) = at("city") {
                    cells[i] = "\"Spring\nfield\"".into();
                    want = None;
                }
            }
            // One column too many.
            2 => {
                cells.push("stray".into());
                want = None;
            }
            // One column too few.
            3 => {
                let cut = at("postal_code")
                    .or(at("Location"))
                    .or(at("Notes"))
                    .unwrap();
                cells.remove(cut);
                want = None;
            }
            4 if kind == Kind::Lease => {
                cells[at("country").unwrap()] = String::new();
                want = None;
            }
            5 => {
                cells[at(start_col).unwrap()] = String::new();
                want = None;
            }
            _ => {}
        }
        if quoted {
            cells.push(String::new());
        }
        if unknown || headless || doubled || quoted {
            want = None;
        }
        lines.push(cells.join(","));
        let number = lines.len();
        rows.push((number, marker, want));
    }
    // An unknown header line is named too: it can be a data row of a file with no header.
    let newline = if r.chance(3) { "\r\n" } else { "\n" };
    let mut text = lines.join(newline);
    if r.chance(4) {
        text = format!("\u{feff}{text}");
    }
    if r.chance(2) {
        text.push_str(newline);
    }
    if titled {
        rows.push((1, "title".into(), None));
    }
    File { text, rows }
}

/// What is lost or wrong for one file, after its collect.
fn check(f: &File, name: &str, saved: &[Value], mark: &str, answers: &str) -> Vec<String> {
    let names = named(answers, name);
    let mut wrong = vec![];
    for (number, marker, want) in &f.rows {
        let got: Vec<(String, String)> = saved
            .iter()
            .filter(|v| {
                v[mark]
                    .as_str()
                    .is_some_and(|s| s.trim_start_matches("study: ") == marker)
            })
            .map(|v| {
                let s = |k: &str| v[k].as_str().unwrap_or("").to_string();
                (s("from"), s("to"))
            })
            .collect();
        let is_named = names.contains(number);
        if mark == "address"
            && saved
                .iter()
                .any(|v| v[mark] == json!(marker) && v["country"] != json!("Freedonia"))
        {
            wrong.push(format!(
                "{name} row {number}: the country is not as written"
            ));
        }
        let ok = match want {
            Some(w) => !is_named && got == vec![w.clone()],
            None => is_named && got.is_empty(),
        };
        if !ok {
            wrong.push(format!(
                "{name} row {number}: want {want:?}, saved {got:?}, named {is_named}"
            ));
        }
    }
    wrong
}

fn blocked(out: &str, id: &str) -> bool {
    out.lines()
        .any(|l| l.contains("FAIL") && l.contains(id) && l.contains("not read"))
}

fn property(kind: Kind, seeds: u64) {
    let (name, command, list, mark) = match kind {
        Kind::Lease => ("leases.csv", "leases", "addresses", "address"),
        Kind::Position => ("Positions.csv", "linkedin", "activities", "what"),
        Kind::Education => ("Education.csv", "linkedin", "activities", "what"),
    };
    let bad = many(seeds, |seed, u| {
        let mut r = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        let f = file(&mut r, kind);
        collect(u, command, &[(name, &f.text)]);
        let (out, code) = answers(u);
        let saved = draft(u)
            .get(list)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut wrong = check(&f, name, &saved, mark, &out);
        let any = f.rows.iter().any(|(_, _, w)| w.is_none());
        if any && (code == 0 || !blocked(&out, list)) {
            wrong.push("a row is named and `answers` does not block".into());
        }
        if !any && blocked(&out, list) {
            wrong.push("a false warning".into());
        }
        // The owner fixes the file and collects again: the warning is gone.
        let fixed = match kind {
            Kind::Lease => "from,to,country\n2020-01-01,present,Canada\n",
            Kind::Position => "Title,Started On,Finished On\nDev,Jan 2020,\n",
            Kind::Education => "Degree Name,Start Date,End Date\nBSc,2015,2019\n",
        };
        collect(u, command, &[(name, fixed)]);
        let (out, _) = answers(u);
        if blocked(&out, list) || !named(&out, name).is_empty() {
            wrong.push("the warning stays after the file is fixed".into());
        }
        (!wrong.is_empty()).then(|| format!("seed {seed}: {}\n{:?}", wrong.join("; "), f.text))
    });
    none_fail(&bad, seeds, name);
}

/// Runs each seed with an empty user folder, on several threads: most of the time is the disk.
fn many(seeds: u64, one: impl Fn(u64, &Path) -> Option<String> + Sync) -> Vec<String> {
    const THREADS: u64 = 16;
    static RUN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let run = RUN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mut bad: Vec<(u64, String)> = std::thread::scope(|s| {
        let parts: Vec<_> = (0..THREADS)
            .map(|t| {
                let one = &one;
                s.spawn(move || {
                    let mut bad = vec![];
                    for seed in (1..=seeds).filter(|x| x % THREADS == t) {
                        let u = user(&format!("seed-{run}-{seed}"));
                        bad.extend(one(seed, &u).map(|b| (seed, b)));
                        let _ = std::fs::remove_dir_all(&u);
                    }
                    bad
                })
            })
            .collect();
        parts.into_iter().flat_map(|p| p.join().unwrap()).collect()
    });
    bad.sort();
    bad.into_iter().map(|b| b.1).collect()
}

fn none_fail(bad: &[String], seeds: u64, what: &str) {
    assert!(
        bad.is_empty(),
        "{what}: {} of {seeds} fail, first:\n{}",
        bad.len(),
        bad.iter().take(3).cloned().collect::<Vec<_>>().join("\n")
    );
}

#[test]
fn every_lease_row_is_saved_or_named() {
    property(Kind::Lease, 500);
}

#[test]
fn every_linkedin_position_row_is_saved_or_named() {
    property(Kind::Position, 500);
}

#[test]
fn every_linkedin_education_row_is_saved_or_named() {
    property(Kind::Education, 500);
}

// ---- the examples of the issue ----

#[test]
fn the_lease_examples_of_the_issue_are_named_and_block() {
    for (tag, from, to) in [
        ("blank-end", "2024-01-01", ""),
        ("now", "2024-01-01", "now"),
        ("slashes", "01/01/2024", "2024-12-31"),
    ] {
        let u = user(tag);
        let text = format!(
            "from,to,address,city,country\n2025-01-01,present,1 Example Street,Toronto,Canada\n{from},{to},9 Sample Avenue,Town,Freedonia\n"
        );
        let said = collect(&u, "leases", &[("leases.csv", &text)]);
        assert_eq!(named(&said, "leases.csv"), [3], "{tag}: {said}");
        let (out, code) = answers(&u);
        assert!(code != 0 && blocked(&out, "addresses"), "{tag}: {out}");
        assert_eq!(named(&out, "leases.csv"), [3], "{tag}: {out}");
    }
}

#[test]
fn the_linkedin_examples_of_the_issue_are_named_and_block() {
    for (tag, from, to) in [
        ("start-slash", "01/2023", ""),
        ("start-sept", "Sept 2022", ""),
        ("end-slash", "Jan 2019", "06/2023"),
        ("end-french", "Jan 2019", "juin 2023"),
    ] {
        let u = user(tag);
        let text = format!("Company Name,Title,Started On,Finished On\nExample,Dev,{from},{to}\n");
        collect(&u, "linkedin", &[("Positions.csv", &text)]);
        let (out, code) = answers(&u);
        assert!(code != 0 && blocked(&out, "activities"), "{tag}: {out}");
        assert_eq!(named(&out, "Positions.csv"), [2], "{tag}: {out}");
        assert!(
            draft(&u).get("activities").is_none(),
            "{tag}: never read as present"
        );
    }
}

#[test]
fn files_the_reader_does_not_know_are_named() {
    for (tag, kind, name, text) in [
        (
            "semicolons",
            "leases",
            "leases.csv",
            "from;to;country\n2020-01-01;present;Canada\n",
        ),
        (
            "stray-quote",
            "leases",
            "leases.csv",
            "from,to,address,country\n2020-01-01,2021-01-01,12\" pipe,Freedonia\n",
        ),
        (
            "open-quote",
            "leases",
            "leases.csv",
            "from,to,country,address\n2020-01-01,present,Canada,\"Elm\n2019-01-01,2019-12-31,Freedonia,Oak\n",
        ),
        (
            "other-name",
            "linkedin",
            "linkedin.csv",
            "Title,Started On,Finished On\nDev,Jan 2020,\n",
        ),
    ] {
        let u = user(tag);
        collect(&u, kind, &[(name, text)]);
        let (out, code) = answers(&u);
        assert!(
            code != 0 && out.contains(name) && out.contains("not read"),
            "{tag}: {out}"
        );
    }
}

#[test]
fn a_second_positions_file_is_read_too() {
    let u = user("two-files");
    let head = "Title,Started On,Finished On\n";
    let (a, b) = (
        format!("{head}One,Jan 2019,Feb 2020\n"),
        format!("{head}Two,Mar 2020,\n"),
    );
    collect(
        &u,
        "linkedin",
        &[("Positions.csv", &a), ("Positions (1).csv", &b)],
    );
    assert_eq!(draft(&u)["activities"].as_array().unwrap().len(), 2);
}

#[test]
fn normal_exports_give_no_warning() {
    let u = user("normal");
    collect(
        &u,
        "linkedin",
        &[
            (
                "Positions.csv",
                "Company Name,Title,Description,Location,Started On,Finished On\nExample Corp,Developer,\"Builds things.\n\nShips \"\"them\"\", too\",\"Toronto, Ontario, Canada\",Mar 2022,\nSample Inc,Developer,,,Jan 2019,Feb 2022\n",
            ),
            (
                "Education.csv",
                "School Name,Start Date,End Date,Notes,Degree Name,Activities\nExample University,2012,2016,\"a\nb\",BSc,\n",
            ),
            (
                "Email Addresses.csv",
                "Email Address,Confirmed,Primary,Updated On\nalex@example.com,Yes,Yes,1/1/20\n",
            ),
            (
                "PhoneNumbers.csv",
                "Extension,Number,Type\n,+1 555 010 0000,Mobile\n",
            ),
        ],
    );
    collect(
        &u,
        "leases",
        &[(
            "leases.csv",
            "from,to,address,city,country,postal_code\r\n2023-05-01,present,\"1 Example Street, Apt 2\",Toronto,Canada,A1A 1A1\r\n2019-01-01,2023-04-30,9 Sample Avenue,Toronto,Canada,\r\n",
        )],
    );
    let (out, _) = answers(&u);
    assert!(
        !out.contains("not read") && !out.contains("older version"),
        "{out}"
    );
}

// ---- after the warning: fix, put, restore, an older draft ----

fn ready_but_for_the_lists(u: &Path) {
    let years: String = (2021..=2025)
        .map(|y| format!("[[taxes.years]]\nyear = {y}\nrequired = true\nfiled = true\n"))
        .collect();
    put(
        u,
        &format!(
            r#"method = "online"
service_language = "English"
accommodation = "none"
uci = "0000000042"
other_names = []
name_changed_since_pr = false
marital_status = "single"
birth_date = "1990-04-02"
pr_date = "2021-01-10"
sign_date = "2026-11-07"
temp_periods = []
trips = []
other_status = [{{country = "Freedonia", status = "citizen"}}]
ids = ["pr-card", "drivers-licence"]
language_proof = "celpip"
prohibitions_none = true
representative = false
police_certificates = []
certificate = "electronic"
consent_mp = false
consent_electors = true
city = "Toronto"
[name]
family = "Canaryson"
given = "Alex"
[contact]
address = "1 Example Street"
postal_code = "A1A 1A1"
phone = "+1 555 010 0000"
email = "alex@example.com"
[[passports]]
number = "X0CANARY"
country = "Freedonia"
issued = "2020-01-01"
expires = "2032-01-01"
[taxes]
sin = "046454286"
cra_consent = true
{years}"#
        ),
    );
}

const LEASES: &str = "from,to,address,city,country,postal_code\n2019-01-01,present,1 Example Street,Toronto,Canada,A1A 1A1\n";
const LEASES_BAD: &str = "from,to,address,city,country,postal_code\n2019-01-01,present,1 Example Street,Toronto,Canada,A1A 1A1\n2018-01-01,now,9 Sample Avenue,Town,Freedonia,\n";
const JOBS: &str = "Company Name,Title,Location,Started On,Finished On\nExample Corp,Developer,\"Toronto, Canada\",Jan 2019,\n";

#[test]
fn ready_is_reachable_once_the_file_is_fixed() {
    let u = user("ready");
    ready_but_for_the_lists(&u);
    collect(&u, "linkedin", &[("Positions.csv", JOBS)]);
    collect(&u, "leases", &[("leases.csv", LEASES_BAD)]);
    let (out, code) = answers(&u);
    assert!(code != 0 && blocked(&out, "addresses"), "{out}");
    collect(&u, "leases", &[("leases.csv", LEASES)]);
    let (out, code) = answers(&u);
    assert_eq!(code, 0, "{out}");
    assert!(!out.contains("not read"), "{out}");
}

#[test]
fn a_put_answers_the_row_and_a_restore_opens_it_again() {
    let u = user("put");
    collect(&u, "leases", &[("leases.csv", LEASES_BAD)]);
    put(
        &u,
        "[[addresses]]\nfrom = \"2019-01-01\"\nto = \"present\"\ncountry = \"Canada\"\n",
    );
    let (out, _) = answers(&u);
    assert!(!blocked(&out, "addresses"), "{out}");
    // The same row read again stays answered.
    collect(&u, "leases", &[("leases.csv", LEASES_BAD)]);
    let (out, _) = answers(&u);
    assert!(!blocked(&out, "addresses"), "{out}");
    let (v, _) = run(&u, &["versions"]);
    let before_put = v
        .lines()
        .rfind(|l| l.ends_with(".sqv"))
        .unwrap()
        .to_string();
    run(&u, &["restore", &before_put]);
    let (out, _) = answers(&u);
    assert!(blocked(&out, "addresses"), "{out}");
}

#[test]
fn a_draft_from_an_older_reader_is_not_ready() {
    let u = user("older");
    ready_but_for_the_lists(&u);
    collect(&u, "linkedin", &[("Positions.csv", JOBS)]);
    collect(&u, "leases", &[("leases.csv", LEASES)]);
    let file = D::answers_file(&u);
    let mut a = D::read_answers(&file).unwrap();
    a.remove("_files");
    D::write_answers(&file, &a).unwrap();
    let (out, code) = answers(&u);
    assert!(code != 0 && out.contains("older version"), "{out}");
    assert_eq!(a.get("_sources").unwrap()["addresses"], json!("leases"));
    collect(&u, "linkedin", &[("Positions.csv", JOBS)]);
    collect(&u, "leases", &[("leases.csv", LEASES)]);
    // main skipped rows without a word, so reading the files again is not enough.
    let (out, code) = answers(&u);
    assert!(code != 0 && out.contains("older version"), "{out}");
    for list in ["addresses", "activities"] {
        let rows = draft(&u)[list].clone();
        put(
            &u,
            &D::to_toml(&A::Answers::from_iter([(list.to_string(), rows)])),
        );
    }
    let (out, code) = answers(&u);
    assert_eq!(code, 0, "{out}");
}

// ---- random histories: many files, many collects, puts and restores ----

/// The command's answer also when it ends with an error.
fn try_run(u: &Path, args: &[String]) -> String {
    let today = NaiveDate::parse_from_str(TODAY, "%Y-%m-%d").unwrap();
    judge::run(args, u, today).map_or_else(|e| e, |o| o.0)
}

/// One row of a generated file. `bad` rows have an end that must not be read.
#[derive(Clone, Debug, PartialEq)]
struct Home {
    marker: String,
    year: u64,
    bad: bool,
}
impl Home {
    fn days(&self) -> (String, String) {
        (
            format!("{}-01-10", self.year),
            format!("{}-11-20", self.year),
        )
    }
}

/// Table 0: leases. 1: LinkedIn jobs. 2: LinkedIn schools. (list, the field with the marker)
const LISTS: [(&str, &str); 3] = [
    ("addresses", "address"),
    ("activities", "what"),
    ("activities", "what"),
];
const PATHS: [(usize, &str); 8] = [
    (0, "a/leases.csv"),
    (0, "a/home.csv"),
    (0, "a/old-home.csv"),
    (0, "b/leases.csv"),
    (1, "a/Positions.csv"),
    (1, "a/Positions (1).csv"),
    (2, "a/Education.csv"),
    (2, "a/Education (1).csv"),
];

fn text_of(table: usize, rows: &[Home], blank: bool) -> String {
    let head = [
        "from,to,address,city,country",
        "Title,Started On,Finished On",
        "Degree Name,Start Date,End Date",
    ][table];
    if rows.is_empty() && blank {
        return String::new();
    }
    let mut out = format!("{head}\n");
    for h in rows {
        let (from, mut to) = h.days();
        if h.bad {
            to = "now".into();
        }
        let m = &h.marker;
        out += &if table == 0 {
            format!("{from},{to},{m},Town,Freedonia\n")
        } else {
            format!("{m},{from},{to}\n")
        };
    }
    out
}

#[derive(Default)]
struct Model {
    /// Each file as the owner has it now.
    disk: Vec<Vec<Home>>,
    /// Rows that must be saved, or named, or covered: (line in the file, row).
    known: Vec<Vec<(usize, Home)>>,
    covered: BTreeSet<String>,
}

/// A row as a `put` covers it: a readable one by what it says, an unread one by its place.
fn key(path: usize, line: usize, h: &Home) -> String {
    if h.bad {
        format!("{path} {line} {h:?}")
    } else {
        format!("{} {}", h.marker, h.year)
    }
}

impl Model {
    fn collect(&mut self, path: usize) {
        let new: Vec<(usize, Home)> = self.disk[path]
            .iter()
            .enumerate()
            .map(|(i, h)| (i + 2, h.clone()))
            .collect();
        if new.iter().any(|(_, h)| !h.bad) {
            self.known[path] = new;
        } else {
            // A file with no readable row changes nothing: its unread rows are open too.
            for r in new {
                if !self.known[path].contains(&r) {
                    self.known[path].push(r);
                }
            }
        }
    }
}

/// Every known row against the draft and `answers`. `clean`: no `put` or `restore` yet.
fn judge_state(u: &Path, m: &Model, clean: bool) -> Vec<String> {
    let (out, _) = answers(u);
    let d = draft(u);
    let mut wrong = vec![];
    for (table, (list, mark)) in LISTS.iter().enumerate() {
        let saved: Vec<Value> = d
            .get(*list)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let marker = |v: &Value| {
            v[*mark]
                .as_str()
                .unwrap_or("")
                .trim_start_matches("study: ")
                .to_string()
        };
        let has = |h: &Home| {
            let (from, to) = h.days();
            saved
                .iter()
                .filter(|v| {
                    marker(v) == h.marker
                        && v["from"] == json!(from)
                        && v["to"] == json!(to)
                        && (table != 0 || v["country"] == json!("Freedonia"))
                })
                .count()
        };
        for (p, (_, path)) in PATHS.iter().enumerate().filter(|(_, x)| x.0 == table) {
            let name = path.split('/').next_back().unwrap();
            for (line, h) in &m.known[p] {
                if m.covered.contains(&key(p, *line, h)) {
                    continue;
                }
                let is_named = named(&out, name).contains(line) && blocked(&out, list);
                let ok = if h.bad {
                    is_named
                } else {
                    has(h) == 1 || is_named
                };
                if !ok {
                    wrong.push(format!("{path} line {line} is lost: {h:?}"));
                }
                if !h.bad && has(h) > 1 {
                    wrong.push(format!("{path} line {line} is kept twice"));
                }
            }
        }
        if clean {
            let known: Vec<&Home> = PATHS
                .iter()
                .enumerate()
                .filter(|(_, (t, _))| LISTS[*t].0 == *list)
                .flat_map(|(p, _)| m.known[p].iter().map(|r| &r.1))
                .collect();
            if blocked(&out, list) != known.iter().any(|h| h.bad) {
                wrong.push(format!("{list}: blocked is {}", blocked(&out, list)));
            }
            for v in &saved {
                if !known.iter().any(|h| !h.bad && h.marker == marker(v)) {
                    wrong.push(format!("{list}: {} is in no file", marker(v)));
                }
            }
        }
    }
    if !wrong.is_empty() {
        wrong.push(out);
    }
    wrong
}

fn versions(u: &Path) -> Vec<String> {
    try_run(u, &["versions".to_string()])
        .lines()
        .filter(|l| l.ends_with(".sqv"))
        .map(str::to_string)
        .collect()
}

/// One random history, judged after every step.
fn history(seed: u64, u: &Path) -> Option<String> {
    let mut r = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let mut m = Model {
        disk: vec![vec![]; PATHS.len()],
        known: vec![vec![]; PATHS.len()],
        ..Model::default()
    };
    let mut next_marker = 0;
    let mut clean = true;
    let mut log: Vec<String> = vec![];
    // What the puts covered, in the draft each version keeps.
    let mut at: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for _ in 0..3 + r.n(6) {
        let before = versions(u);
        let covered = m.covered.clone();
        match r.n(10) {
            0 | 1 => {
                // A put of one list: some of the saved rows and one of the owner's own.
                let list = LISTS[r.n(2) as usize].0;
                let mut rows: Vec<Value> = draft(u)
                    .get(list)
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                rows.retain(|_| !r.chance(3));
                let mut own =
                    json!({"from": "1990-01-01", "to": "1990-02-01", "country": "Canada"});
                if list == "activities" {
                    own["what"] = json!("own");
                }
                rows.push(own);
                let toml = D::to_toml(&A::Answers::from_iter([(list.to_string(), json!(rows))]));
                put(u, &toml);
                for (p, (t, _)) in PATHS.iter().enumerate() {
                    if LISTS[*t].0 == list {
                        for (line, h) in &m.known[p] {
                            m.covered.insert(key(p, *line, h));
                        }
                    }
                }
                clean = false;
                log.push(format!("put {list}: {toml:?}"));
            }
            2 if !before.is_empty() => {
                let name = before[r.n(before.len() as u64) as usize].clone();
                try_run(u, &["restore".to_string(), name.clone()]);
                m.covered = at.get(&name).cloned().unwrap_or_default();
                clean = false;
                log.push(format!("restore {name}"));
            }
            _ => {
                let kind = r.n(2);
                let mine: Vec<usize> = (0..PATHS.len())
                    .filter(|p| (PATHS[*p].0 == 0) == (kind == 0))
                    .collect();
                let mut picked: Vec<usize> = vec![];
                for _ in 0..1 + r.n(3) {
                    let p = mine[r.n(mine.len() as u64) as usize];
                    if !picked.contains(&p) {
                        picked.push(p);
                    }
                }
                let mut args = vec![
                    "collect".to_string(),
                    if kind == 0 { "leases" } else { "linkedin" }.to_string(),
                ];
                for &p in &picked {
                    let (table, path) = PATHS[p];
                    let mut blank = false;
                    // The owner edits the file, renames another one to it, or leaves it.
                    match r.n(8) {
                        0 => m.disk[p].clear(),
                        1 => {
                            m.disk[p].clear();
                            blank = true;
                        }
                        2 => m.disk[p].iter_mut().for_each(|h| h.bad = false),
                        3 => {
                            let from = mine[r.n(mine.len() as u64) as usize];
                            // Never a file this command still has to read.
                            if PATHS[from].0 == table && !picked.contains(&from) {
                                m.disk[p] = std::mem::take(&mut m.disk[from]);
                                let _ = std::fs::remove_file(u.join(PATHS[from].1));
                            }
                        }
                        4 if !m.disk[p].is_empty() => {
                            let i = r.n(m.disk[p].len() as u64) as usize;
                            m.disk[p].remove(i);
                        }
                        // The same row in two files.
                        5 => {
                            let all: Vec<Home> = (0..PATHS.len())
                                .filter(|q| PATHS[*q].0 == table && *q != p)
                                .flat_map(|q| m.disk[q].clone())
                                .collect();
                            if !all.is_empty() {
                                let h = all[r.n(all.len() as u64) as usize].clone();
                                if !m.disk[p].iter().any(|x| x.marker == h.marker) {
                                    m.disk[p].push(h);
                                }
                            }
                        }
                        _ => {}
                    }
                    if m.disk[p].is_empty() && !blank && !r.chance(3) {
                        for _ in 0..1 + r.n(3) {
                            next_marker += 1;
                            m.disk[p].push(Home {
                                marker: format!("M{next_marker}"),
                                year: 2000 + r.n(20),
                                bad: r.chance(3),
                            });
                        }
                    }
                    let file = u.join(path);
                    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
                    std::fs::write(&file, text_of(table, &m.disk[p], blank)).unwrap();
                    args.push(file.to_string_lossy().to_string());
                }
                let said = try_run(u, &args);
                assert!(!said.starts_with("cannot read"), "{said}");
                for &p in &picked {
                    m.collect(p);
                }
                let shown: Vec<_> = picked.iter().map(|p| (PATHS[*p].1, &m.disk[*p])).collect();
                log.push(format!("collect {shown:?}"));
            }
        }
        for v in versions(u) {
            if !before.contains(&v) {
                at.insert(v, covered.clone());
            }
        }
        let wrong = judge_state(u, &m, clean);
        if !wrong.is_empty() {
            return Some(format!(
                "seed {seed}, {} steps:\n{}\n{}",
                log.len(),
                log.join("\n"),
                wrong.join("\n")
            ));
        }
    }
    None
}

#[test]
fn no_row_is_lost_in_any_history() {
    let mut bad = many(1000, history);
    // The shortest history first.
    bad.sort_by_key(String::len);
    none_fail(&bad, 1000, "histories");
}

/// The saved lists and the named rows of a draft.
fn lists_and_named(u: &Path) -> (Value, Value, Vec<String>) {
    let d = draft(u);
    let mut fails: Vec<String> = answers(u)
        .0
        .lines()
        .filter(|l| l.contains("not read"))
        .flat_map(|l| l.split("; "))
        .map(str::to_string)
        .collect();
    fails.sort();
    let list = |k: &str| d.get(k).cloned().unwrap_or(Value::Null);
    (list("addresses"), list("activities"), fails)
}

#[test]
fn one_file_after_another_gives_the_same_draft_as_all_at_once() {
    let bad = many(200, |seed, u| {
        let mut r = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        let kind = [Kind::Lease, Kind::Position][r.n(2) as usize];
        let (command, names): (&str, [&str; 3]) = match kind {
            Kind::Lease => ("leases", ["a.csv", "b.csv", "c.csv"]),
            _ => (
                "linkedin",
                ["Positions.csv", "Positions (1).csv", "Education.csv"],
            ),
        };
        let files: Vec<(&str, String)> = names
            .iter()
            .take(2 + r.n(2) as usize)
            .map(|n| {
                let k = if n.starts_with("Education") {
                    Kind::Education
                } else {
                    kind
                };
                let text = if r.chance(5) {
                    String::new()
                } else {
                    file(&mut r, k).text
                };
                (*n, text)
            })
            .collect();
        let dir = u.join("src");
        std::fs::create_dir_all(&dir).unwrap();
        let mut order: Vec<String> = files
            .iter()
            .map(|(n, t)| {
                std::fs::write(dir.join(n), t).unwrap();
                dir.join(n).to_string_lossy().to_string()
            })
            .collect();
        let collect = |u: &Path, files: &[String]| {
            let mut a = vec!["collect".to_string(), command.to_string()];
            a.extend_from_slice(files);
            try_run(u, &a);
        };
        let (one, all) = (u.join("one"), u.join("all"));
        std::fs::create_dir_all(&one).unwrap();
        std::fs::create_dir_all(&all).unwrap();
        collect(&all, &order);
        if r.chance(2) {
            order.reverse();
        }
        for f in &order {
            collect(&one, std::slice::from_ref(f));
        }
        let (a, b) = (lists_and_named(&one), lists_and_named(&all));
        (a != b).then(|| format!("seed {seed}: {files:?}\none: {a:?}\nall: {b:?}"))
    });
    none_fail(&bad, 200, "orders");
}

// ---- the review's cases ----

const HOME_OK: &str =
    "from,to,address,city,country\n2025-01-01,present,1 Example Street,Toronto,Canada\n";
const ABROAD_OPEN: &str =
    "from,to,address,city,country\n2024-01-01,now,9 Sample Avenue,Town,Freedonia\n";

#[test]
fn a_draft_from_main_stays_blocked_until_a_put() {
    let u = user("main-draft");
    collect(&u, "leases", &[("old.csv", HOME_OK)]);
    let file = D::answers_file(&u);
    let mut a = D::read_answers(&file).unwrap();
    // `main` keeps no record of the files.
    a.remove("_files");
    D::write_answers(&file, &a).unwrap();
    let other = "from,to,country\n2020-01-01,2021-01-01,Canada\n";
    collect(&u, "leases", &[("other.csv", other)]);
    let (out, code) = answers(&u);
    assert!(code != 0 && blocked(&out, "addresses"), "{out}");
    // The saved home that no file gave since is named.
    assert!(out.contains("2025-01-01 to present"), "{out}");
    put(
        &u,
        "[[addresses]]\nfrom = \"2025-01-01\"\nto = \"present\"\ncountry = \"Canada\"\n",
    );
    let (out, _) = answers(&u);
    assert!(!blocked(&out, "addresses"), "{out}");
}

#[test]
fn police_is_not_final_while_a_home_row_is_open() {
    let u = user("police");
    ready_but_for_the_lists(&u);
    collect(&u, "leases", &[("leases.csv", LEASES)]);
    let (out, _) = run(&u, &["police"]);
    assert!(!out.contains("not final"), "{out}");
    collect(&u, "leases", &[("abroad.csv", ABROAD_OPEN)]);
    let (out, _) = run(&u, &["police"]);
    assert!(out.contains("not final"), "{out}");
}

#[test]
fn a_file_that_is_not_utf8_blocks_and_the_others_are_read() {
    let u = user("utf16");
    let dir = u.join("export");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("Education.csv"), [0xff, 0xfe, 0x41, 0x00]).unwrap();
    std::fs::write(
        dir.join("Positions.csv"),
        "Title,Started On,Finished On\nDev,Jan 2020,\n",
    )
    .unwrap();
    let said = try_run(
        &u,
        &["collect-all".to_string(), dir.to_string_lossy().to_string()],
    );
    assert_eq!(
        draft(&u)["activities"].as_array().unwrap().len(),
        1,
        "{said}"
    );
    assert!(said.contains("no readable row in Education.csv"), "{said}");
    let (out, code) = answers(&u);
    assert!(
        code != 0 && blocked(&out, "activities") && out.contains("Education.csv"),
        "{out}"
    );
}

#[test]
fn a_damaged_draft_says_to_collect_every_reader_again() {
    let u = user("damaged");
    collect(&u, "leases", &[("leases.csv", HOME_OK)]);
    collect(
        &u,
        "leases",
        &[("b.csv", "from,to,country\n2020-01-01,2021-01-01,Canada\n")],
    );
    let (v, _) = run(&u, &["versions"]);
    let name = v.lines().find(|l| l.ends_with(".sqv")).unwrap().to_string();
    std::fs::write(D::answers_file(&u), "damaged").unwrap();
    let (out, _) = run(&u, &["restore", &name]);
    assert!(
        out.contains("collect leases") && out.contains("collect linkedin"),
        "{out}"
    );
}
