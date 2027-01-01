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
            std::env::set_var("PAPERBEAVER_SETTINGS", tmp.join("settings.toml"));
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
    many_of(&(1..=seeds).collect::<Vec<_>>(), one)
}

fn many_of(seeds: &[u64], one: impl Fn(u64, &Path) -> Option<String> + Sync) -> Vec<String> {
    const THREADS: u64 = 16;
    static RUN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let run = RUN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mut bad: Vec<(u64, String)> = std::thread::scope(|s| {
        let parts: Vec<_> = (0..THREADS)
            .map(|t| {
                let one = &one;
                s.spawn(move || {
                    let mut bad = vec![];
                    for &seed in seeds.iter().filter(|x| **x % THREADS == t) {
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

/// Needs both the lease records (#35) and the shared-day warning (#50).
#[test]
fn a_restore_names_an_unread_lease_row_and_a_shared_day() {
    let u = user("restore-row-and-day");
    let trip = |left: &str, back: &str| {
        format!("[[trips]]\nleft = \"{left}\"\nreturned = \"{back}\"\ncountry = \"France\"\n")
    };
    let two = trip("2025-03-01", "2025-03-10") + &trip("2025-03-10", "2025-03-20");
    put(&u, &two);
    put(&u, &trip("2025-03-01", "2025-03-20"));
    let (v, _) = run(&u, &["versions"]);
    let with_two = v
        .lines()
        .rfind(|l| l.ends_with(".sqv"))
        .unwrap()
        .to_string();
    // Only the current draft knows the row it could not read.
    collect(&u, "leases", &[("leases.csv", LEASES_BAD)]);
    let (said, _) = run(&u, &["restore", &with_two]);
    let (out, _) = answers(&u);
    // Row 3 was never read; row 2 is not in the older version's list.
    assert_eq!(named(&out, "leases.csv"), [2, 3], "{out}");
    let day = "two saved trips share these days: 2025-03-10";
    assert!(said.contains(day), "{said}");
    assert!(out.contains(day), "{out}");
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

/// One row of a generated file. `bad` rows have an end that must not be read. `tail` moves
/// the end day, so two files can give one home with other days.
#[derive(Clone, Debug, PartialEq)]
struct Home {
    marker: String,
    year: u64,
    tail: u64,
    bad: bool,
    /// 0: as given. 1: the next stay there, from the day that one ends. 2: cut shorter.
    part: u8,
}
impl Home {
    fn days(&self) -> (String, String) {
        let (y, end) = (self.year, 20 + self.tail);
        let (from, to) = match self.part {
            0 => (format!("{y}-01-10"), format!("{y}-11-{end}")),
            1 => (format!("{y}-11-{end}"), format!("{y}-12-15")),
            _ => (format!("{y}-01-10"), format!("{y}-06-15")),
        };
        (from, to)
    }

    /// What the app reads of this row: two rows that read the same are one row, however the
    /// model made them. A row with no end date has no last day.
    fn read_as(&self) -> (&str, String, String) {
        let (from, to) = self.days();
        (
            &self.marker,
            from,
            if self.bad { String::new() } else { to },
        )
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Form {
    #[default]
    Plain,
    /// No line of column names.
    Headless,
    /// Not UTF-8 text.
    Utf16,
    /// Text above the column names.
    Titled,
}

#[derive(Clone, Debug, Default)]
struct Disk {
    rows: Vec<Home>,
    form: Form,
    /// The title of a `Titled` file.
    title: u64,
    /// With no rows: no line of column names either.
    blank: bool,
    exists: bool,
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
const CONTACT: &str = "a/Email Addresses.csv";
/// The files `collect-all` takes from each folder, by their names.
const FOLDERS: [(&str, &[usize]); 2] = [("a", &[0, 4, 5, 6, 7]), ("b", &[3])];

fn text_of(table: usize, d: &Disk) -> Vec<u8> {
    let head = [
        "from,to,address,city,country",
        "Title,Started On,Finished On",
        "Degree Name,Start Date,End Date",
    ][table];
    if d.rows.is_empty() && d.blank {
        return vec![];
    }
    let mut out = match d.form {
        Form::Headless if !d.rows.is_empty() => String::new(),
        Form::Titled => format!("My list {}\n{head}\n", d.title),
        _ => format!("{head}\n"),
    };
    for h in &d.rows {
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
    if d.form == Form::Utf16 {
        return utf16(&out);
    }
    out.into_bytes()
}

fn utf16(text: &str) -> Vec<u8> {
    let mut out = vec![0xff, 0xfe];
    out.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
    out
}

#[derive(Clone, Default)]
struct Model {
    /// Each file as the owner has it now.
    disk: Vec<Disk>,
    /// Rows that must be saved, or named, or covered: (line in the file, row).
    known: Vec<Vec<(usize, Home)>>,
    /// Problems with a whole file or a line above the columns, by what was in the file.
    whole: Vec<BTreeSet<String>>,
    /// The same for the contact file.
    contact: BTreeSet<String>,
    /// What a draft as `main` writes it had saved, by list: no file is on record for it.
    older: BTreeMap<&'static str, Vec<(String, String)>>,
    covered: BTreeSet<String>,
    /// Lists of a draft that was lost: not ready until a `put`.
    lost: BTreeSet<String>,
    /// Every stay that a list held: (list, place, from, to). When its place leaves the list,
    /// it is named until a `put`. What else is a removal: see the histories of single actions.
    given: BTreeSet<(String, String, String, String)>,
}

/// A row as a `put` covers it: a readable one by what it says, an unread one by its place.
fn key(path: usize, line: usize, h: &Home) -> String {
    if h.bad {
        format!("{path} {line} {:?}", h.read_as())
    } else {
        format!("{:?}", h.read_as())
    }
}

impl Model {
    fn new() -> Model {
        Model {
            disk: vec![Disk::default(); PATHS.len()],
            known: vec![vec![]; PATHS.len()],
            whole: vec![BTreeSet::new(); PATHS.len()],
            ..Model::default()
        }
    }

    fn collect(&mut self, path: usize) {
        let d = &self.disk[path];
        let (table, _) = PATHS[path];
        let mut new: Vec<(usize, Home)> = vec![];
        let mut whole = BTreeSet::new();
        let content = format!("{path} {:?}", text_of(table, d));
        match d.form {
            Form::Utf16 if !(d.rows.is_empty() && d.blank) => {
                whole.insert(content);
            }
            // The first row is taken for the column names: no row can be read.
            Form::Headless if !d.rows.is_empty() => {
                whole.insert(content);
                new.extend(d.rows.iter().enumerate().skip(1).map(|(i, h)| {
                    let mut h = h.clone();
                    h.bad = true;
                    (i + 1, h)
                }));
            }
            form => {
                let first = if form == Form::Titled && !(d.rows.is_empty() && d.blank) {
                    whole.insert(format!("{path} title {}", d.title));
                    3
                } else {
                    2
                };
                new.extend(
                    d.rows
                        .iter()
                        .enumerate()
                        .map(|(i, h)| (i + first, h.clone())),
                );
            }
        }
        if new.iter().any(|(_, h)| !h.bad) {
            self.known[path] = new;
            self.whole[path] = whole;
        } else {
            // A file with no readable row changes nothing: its problems are open too.
            for r in new {
                if !self.known[path].contains(&r) {
                    self.known[path].push(r);
                }
            }
            self.whole[path].extend(whole);
        }
    }

    fn put(&mut self, list: &str) {
        for (p, (t, _)) in PATHS.iter().enumerate() {
            if LISTS[*t].0 == list {
                for (line, h) in &self.known[p] {
                    self.covered.insert(key(p, *line, h));
                }
                self.covered.extend(self.whole[p].iter().cloned());
            }
        }
        if list == "activities" {
            self.covered.extend(self.contact.iter().cloned());
        }
        self.covered.insert(format!("older {list}"));
        self.lost.remove(list);
        self.given.retain(|g| g.0 != list);
    }

    /// The stays whose place no saved row has now.
    fn gone(&self, list: &str, saved: &[Value]) -> Vec<(String, String)> {
        let mine = self.given.iter().filter(|g| g.0 == list);
        let open = mine.filter(|g| !saved.iter().any(|v| place_of(v) == g.1));
        open.map(|g| (g.2.clone(), g.3.clone())).collect()
    }

    fn note_given(&mut self, list: &str, saved: &[Value]) {
        for v in saved {
            let text = |k: &str| v[k].as_str().unwrap().to_string();
            let stay = (list.to_string(), place_of(v), text("from"), text("to"));
            self.given.insert(stay);
        }
    }

    /// Before a `restore`: it may take back what the draft holds, never what is gone from it.
    fn keep_only_gone(&mut self, u: &Path) {
        for list in ["addresses", "activities"] {
            let saved = saved_list(u, list);
            let gone = self.gone(list, &saved);
            self.given
                .retain(|g| g.0 != list || gone.contains(&(g.2.clone(), g.3.clone())));
        }
    }

    fn older_open(&self, list: &str) -> bool {
        self.older.contains_key(list) && !self.covered.contains(&format!("older {list}"))
    }

    /// Two files give one row's home with other days, and neither has the other's row.
    fn disagreements(&self, list: &str) -> Vec<((usize, usize), (usize, usize))> {
        let has = |p: usize, h: &Home| {
            let mut rows = self.known[p].iter();
            rows.any(|(_, x)| x.read_as() == h.read_as())
        };
        let mut out = vec![];
        for p in (0..PATHS.len()).filter(|p| LISTS[PATHS[*p].0].0 == list) {
            for q in (p + 1..PATHS.len()).filter(|q| PATHS[*q].0 == PATHS[p].0) {
                for (l, h) in &self.known[p] {
                    for (m, g) in &self.known[q] {
                        let ((a, b), (c, d)) = (h.days(), g.days());
                        if !h.bad
                            && !g.bad
                            && h.marker == g.marker
                            && (&a, &b) != (&c, &d)
                            && a <= d
                            && c <= b
                            && !has(q, h)
                            && !has(p, g)
                            && !(self.covered.contains(&key(p, *l, h))
                                && self.covered.contains(&key(q, *m, g)))
                        {
                            out.push(((p, *l), (q, *m)));
                        }
                    }
                }
            }
        }
        out
    }
}

/// Does `answers` block this list because of its files?
fn held(out: &str, list: &str) -> bool {
    out.lines().any(|l| {
        l.contains("FAIL")
            && l.contains(list)
            && [
                "not read",
                "do not agree",
                "record of your",
                "not in your list any more",
            ]
            .iter()
            .any(|w| l.contains(w))
    })
}

fn place_of(v: &Value) -> String {
    let field = v["address"].as_str().or(v["what"].as_str());
    field.unwrap_or("").to_string()
}

/// The days that the line about removed rows gives for a list.
fn named_gone(out: &str, list: &str) -> BTreeSet<String> {
    let head = format!("FAIL {list}: these rows are not in your list any more: ");
    let lines = out.lines().filter_map(|l| l.strip_prefix(head.as_str()));
    let days = lines.filter_map(|l| l.split("; add them back").next());
    days.flat_map(|l| l.split("; ").map(str::to_string))
        .collect()
}

/// `held`, without the line about removed rows.
fn held_for_files(out: &str, list: &str) -> bool {
    let gone = format!("FAIL {list}: these rows are not");
    let rest: Vec<&str> = out.lines().filter(|l| !l.starts_with(&gone)).collect();
    held(&rest.join("\n"), list)
}

fn saved_list(u: &Path, list: &str) -> Vec<Value> {
    let d = draft(u);
    d.get(list)
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn name_of(path: usize) -> &'static str {
    PATHS[path].1.split('/').next_back().unwrap()
}

/// Is this saved entry the row `h`, with its days?
fn is_row(table: usize, h: &Home, v: &Value) -> bool {
    let (from, to) = h.days();
    let mark = LISTS[table].1;
    v[mark].as_str().unwrap_or("").trim_start_matches("study: ") == h.marker
        && v["from"] == json!(from)
        && v["to"] == json!(to)
        && (table != 0 || v["country"] == json!("Freedonia"))
}

/// What `answers` names that no file has in its newest reading. `home.csv row` is also the
/// end of `old-home.csv row`, so a name stands for every path that ends with it.
fn stale(out: &str, m: &Model) -> Vec<String> {
    let mut wrong = vec![];
    for name in (0..PATHS.len()).map(name_of).collect::<BTreeSet<_>>() {
        let mut lines = BTreeSet::new();
        for p in (0..PATHS.len()).filter(|p| name_of(*p).ends_with(name)) {
            lines.extend(m.known[p].iter().map(|x| x.0));
            // A problem with a whole file names its first line.
            lines.extend((!m.whole[p].is_empty()).then_some(1));
        }
        for n in named(out, name).into_iter().filter(|n| !lines.contains(n)) {
            wrong.push(format!("{name} row {n} is named, and no file has it now"));
        }
    }
    if m.contact.is_empty() && out.contains("Email Addresses.csv") {
        wrong.push("a fixed contact file is named again".into());
    }
    wrong
}

/// Every known row and problem against the draft and `answers`. `clean`: no `put`,
/// `restore` or older draft. `rebuilt`: the lists the last step built from the files.
fn judge_state(u: &Path, m: &mut Model, clean: bool, rebuilt: &[&str]) -> Vec<String> {
    let (out, _) = answers(u);
    let d = draft(u);
    let mut wrong = stale(&out, m);
    for list in ["addresses", "activities"] {
        let saved: Vec<Value> = d
            .get(list)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let blocked = held(&out, list);
        let mut must = false;
        if m.lost.contains(list) {
            must = true;
            if !blocked || !out.contains("with every file again") {
                wrong.push(format!("{list}: a lost draft does not block"));
            }
        }
        // Any blocking line of the list may give the days: after a `restore` the line about
        // file rows does.
        let fails = out
            .lines()
            .filter(|l| l.starts_with("FAIL") && l.contains(list));
        let fails = fails.collect::<Vec<_>>().join("\n");
        for (from, to) in m.gone(list, &saved) {
            if !fails.contains(&format!("{from} to {to}")) {
                wrong.push(format!("{list}: {from} to {to} is gone without a word"));
            }
        }
        let there: BTreeSet<String> = saved.iter().map(place_of).collect();
        m.given.retain(|g| g.0 != list || !there.contains(&g.1));
        m.note_given(list, &saved);
        // A list built from the files, with no `put` in it, holds only what a file gives now.
        let good: Vec<(usize, &Home)> = (0..PATHS.len())
            .filter(|p| LISTS[PATHS[*p].0].0 == list)
            .flat_map(|p| m.known[p].iter().map(move |x| (PATHS[p].0, &x.1)))
            .filter(|x| !x.1.bad)
            .collect();
        if rebuilt.contains(&list)
            && !good.is_empty()
            && !m.covered.contains(&format!("older {list}"))
        {
            for v in saved
                .iter()
                .filter(|v| !good.iter().any(|(t, h)| is_row(*t, h, v)))
            {
                wrong.push(format!("{list}: saved a row that no file gives now: {v}"));
            }
        }
        // A `restore` can bring back a row that no file gives now. It is named.
        if !good.is_empty()
            && !m.older.contains_key(list)
            && !m.covered.contains(&format!("older {list}"))
        {
            for v in saved
                .iter()
                .filter(|v| !good.iter().any(|(t, h)| is_row(*t, h, v)))
            {
                let days = format!(
                    "{} to {} is in your list and in no file read since",
                    v["from"].as_str().unwrap(),
                    v["to"].as_str().unwrap()
                );
                if !out.contains(&days) {
                    wrong.push(format!("{list}: a row no file gives is not named: {v}"));
                }
            }
        }
        for (p, (table, path)) in PATHS.iter().enumerate() {
            if LISTS[*table].0 != list {
                continue;
            }
            let has = |h: &Home| saved.iter().filter(|v| is_row(*table, h, v)).count();
            if m.whole[p].iter().any(|k| !m.covered.contains(k)) {
                must = true;
                if !blocked || !out.contains(name_of(p)) {
                    wrong.push(format!("{path}: the file problem is not named"));
                }
            }
            for (line, h) in &m.known[p] {
                if m.covered.contains(&key(p, *line, h)) {
                    continue;
                }
                let is_named = named(&out, name_of(p)).contains(line) && blocked;
                must |= h.bad;
                if h.bad && !blocked {
                    wrong.push(format!("{path} line {line} is lost: {h:?}"));
                } else if !h.bad && has(h) != 1 && !is_named {
                    wrong.push(format!("{path} line {line} is lost or twice: {h:?}"));
                }
            }
        }
        for ((p, l), (q, n)) in m.disagreements(list) {
            must = true;
            if !blocked
                || !named(&out, name_of(p)).contains(&l)
                || !named(&out, name_of(q)).contains(&n)
            {
                wrong.push(format!(
                    "{} line {l} and {} line {n} disagree and are not named",
                    PATHS[p].1, PATHS[q].1
                ));
            }
        }
        if list == "activities" && m.contact.iter().any(|k| !m.covered.contains(k)) {
            must = true;
            if !blocked || !out.contains("Email Addresses.csv") {
                wrong.push("the contact file problem is not named".into());
            }
        }
        if m.older_open(list) {
            must = true;
            if !blocked || !out.contains("older version") {
                wrong.push(format!("{list}: an older draft does not block"));
            }
            for (from, to) in &m.older[list] {
                let there = saved
                    .iter()
                    .any(|v| v["from"] == json!(from) && v["to"] == json!(to));
                if !there && !out.contains(&format!("{from} to {to}")) {
                    wrong.push(format!("{list}: a row of the older draft is gone: {from}"));
                }
            }
        }
        if clean && !must && held_for_files(&out, list) {
            wrong.push(format!("{list}: blocked with nothing to do"));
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

/// The kept versions that were not damaged.
fn readable(u: &Path, bad: &BTreeSet<String>) -> Vec<String> {
    let mut all = versions(u);
    all.retain(|v| !bad.contains(v));
    all
}

fn write_file(u: &Path, path: &str, bytes: &[u8]) -> String {
    let file = u.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, bytes).unwrap();
    file.to_string_lossy().to_string()
}

struct History<'a> {
    u: &'a Path,
    r: Rng,
    m: Model,
    next: u64,
    log: Vec<String>,
    /// Dice of their own for neighbour and shortened rows. Not for the histories of `FOUND`.
    shape: Option<Rng>,
}

impl History<'_> {
    fn row(&mut self) -> Home {
        self.next += 1;
        Home {
            marker: format!("M{}", self.next),
            year: 2000 + self.r.n(20),
            tail: 0,
            bad: self.r.chance(4),
            part: 0,
        }
    }

    /// The owner edits a file, renames another one to it, or leaves it.
    fn edit(&mut self, p: usize, picked: &[usize]) {
        let table = PATHS[p].0;
        let others: Vec<usize> = (0..PATHS.len())
            .filter(|q| PATHS[*q].0 == table && *q != p)
            .collect();
        let mut d = std::mem::take(&mut self.m.disk[p]);
        d.blank = false;
        match self.r.n(12) {
            0 => d.rows.clear(),
            1 => {
                d.rows.clear();
                d.blank = true;
            }
            2 => d.rows.iter_mut().for_each(|h| h.bad = false),
            3 => {
                let from = others.get(self.r.n(others.len().max(1) as u64) as usize);
                // Never a file this command still has to read.
                if let Some(&from) = from.filter(|q| !picked.contains(q) && self.m.disk[**q].exists)
                {
                    d = std::mem::take(&mut self.m.disk[from]);
                    let _ = std::fs::remove_file(self.u.join(PATHS[from].1));
                }
            }
            4 if !d.rows.is_empty() => {
                let i = self.r.n(d.rows.len() as u64) as usize;
                d.rows.remove(i);
            }
            // A row of another file: the same, with other days, or a later stay there.
            5..=7 => {
                let all: Vec<Home> = others
                    .iter()
                    .flat_map(|q| self.m.disk[*q].rows.clone())
                    .collect();
                if !all.is_empty() {
                    let mut h = all[self.r.n(all.len() as u64) as usize].clone();
                    match self.r.n(4) {
                        0 => {}
                        1 => h.year = 2030 + self.r.n(5),
                        _ => h.tail = (h.tail + 1) % 3,
                    }
                    d.rows.retain(|x| x.marker != h.marker);
                    d.rows.push(h);
                }
            }
            8 => {
                d.form =
                    [Form::Plain, Form::Headless, Form::Utf16, Form::Titled][self.r.n(4) as usize];
                d.title = self.r.n(1000);
            }
            _ => {}
        }
        if d.rows.is_empty() && !d.blank && !self.r.chance(3) {
            for _ in 0..1 + self.r.n(3) {
                let h = self.row();
                d.rows.push(h);
            }
        }
        if let Some(shape) = &mut self.shape
            && !d.rows.is_empty()
            && shape.chance(4)
        {
            let i = shape.n(d.rows.len() as u64) as usize;
            let mut h = d.rows[i].clone();
            if h.part == 0 && shape.chance(2) {
                h.part = 1;
                d.rows.push(h);
            } else {
                d.rows[i].part = 2;
            }
        }
        d.exists = true;
        self.m.disk[p] = d;
    }

    /// The contact file as the owner has it for this command.
    fn contact(&mut self) -> String {
        let n = self.r.n(1000);
        let text = format!("Email Address,Primary\nalex{n}@example.com,Yes\n");
        if self.r.chance(2) {
            let bytes = utf16(&text);
            self.m.contact.insert(format!("contact {bytes:?}"));
            self.log.push(format!("contact file {n}: not UTF-8"));
            write_file(self.u, CONTACT, &bytes)
        } else {
            self.m.contact.clear();
            self.log.push(format!("contact file {n}: fine"));
            write_file(self.u, CONTACT, text.as_bytes())
        }
    }

    /// Writes the picked files and collects them, with one `collect`.
    fn collect(&mut self, kind: usize, picked: &[usize], contact: bool) {
        let command = if kind == 0 { "leases" } else { "linkedin" };
        let mut args = vec!["collect".to_string(), command.to_string()];
        for &p in picked {
            let bytes = text_of(PATHS[p].0, &self.m.disk[p]);
            args.push(write_file(self.u, PATHS[p].1, &bytes));
        }
        if contact {
            args.push(self.contact());
        }
        let said = try_run(self.u, &args);
        assert!(!said.starts_with("cannot read"), "{said}");
        for &p in picked {
            self.m.collect(p);
        }
        let shown: Vec<_> = picked
            .iter()
            .map(|p| (PATHS[*p].1, &self.m.disk[*p]))
            .collect();
        self.log.push(format!("collect {shown:?}"));
    }

    fn collect_all(&mut self) -> Vec<&'static str> {
        let (folder, names) = FOLDERS[usize::from(self.r.chance(4))];
        let picked: Vec<usize> = names
            .iter()
            .copied()
            .filter(|p| self.m.disk[*p].exists)
            .collect();
        let dir = self.u.join(folder);
        std::fs::create_dir_all(&dir).unwrap();
        // The contact file stays on disk, and is read again.
        if folder == "a" && self.u.join(CONTACT).exists() {
            let bytes = std::fs::read(self.u.join(CONTACT)).unwrap();
            if std::str::from_utf8(&bytes).is_ok() {
                self.m.contact.clear();
            } else {
                self.m.contact.insert(format!("contact {bytes:?}"));
            }
        }
        let said = try_run(
            self.u,
            &["collect-all".to_string(), dir.to_string_lossy().to_string()],
        );
        let mut rebuilt: Vec<&str> = picked.iter().map(|p| LISTS[PATHS[*p].0].0).collect();
        if folder == "a" && self.u.join(CONTACT).exists() {
            rebuilt.push("activities");
        }
        for p in picked {
            self.m.collect(p);
        }
        self.log.push(format!("collect-all {folder}: {said}"));
        rebuilt
    }

    /// Makes the draft one that `main` wrote: the lists, and no record of the files.
    fn start_from_main(&mut self, drop_them: bool) {
        for kind in 0..2 {
            let mine = if kind == 0 { [0, 1] } else { [4, 6] };
            for p in mine {
                self.m.disk[p] = Disk {
                    rows: vec![self.row(), self.row()],
                    exists: true,
                    ..Disk::default()
                };
                self.m.disk[p].rows.iter_mut().for_each(|h| h.bad = false);
            }
            self.collect(kind, &mine, false);
        }
        let file = D::answers_file(self.u);
        let mut a = D::read_answers(&file).unwrap();
        a.remove("_files");
        a.remove("_files_for");
        // The versions `main` kept stay, with no record either.
        for name in versions(self.u) {
            let kept = D::versions_dir(&file).join(name);
            if drop_them {
                std::fs::remove_file(kept).unwrap();
            } else {
                let mut old = D::read_answers(&kept).unwrap();
                old.remove("_files");
                old.remove("_files_for");
                D::write_answers(&kept, &old).unwrap();
            }
        }
        D::write_answers(&file, &a).unwrap();
        for (p, list) in [(0, "addresses"), (4, "activities")] {
            let rows = self.m.known[p..p + 3]
                .iter()
                .flatten()
                .map(|(_, h)| h.days())
                .collect();
            self.m.older.insert(list, rows);
        }
        self.m.known = vec![vec![]; PATHS.len()];
        self.log.push("the draft is now as main writes it".into());
    }

    /// A `put` of one list: the saved rows it keeps and one of the owner's own.
    fn put(&mut self, list: &str, keep_all: bool) {
        let mut rows: Vec<Value> = draft(self.u)
            .get(list)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        rows.retain(|_| keep_all || !self.r.chance(3));
        let mut own = json!({"from": "1990-01-01", "to": "1990-02-01", "country": "Canada"});
        if list == "activities" {
            own["what"] = json!("own");
        }
        if !rows.contains(&own) {
            rows.push(own);
        }
        let toml = D::to_toml(&A::Answers::from_iter([(list.to_string(), json!(rows))]));
        put(self.u, &toml);
        self.m.put(list);
        self.log.push(format!("put {list}: {toml:?}"));
    }

    /// Damages or deletes the draft and restores a version, sometimes two. The record is
    /// then the one the newest kept version holds: `newest` is the model of that draft.
    fn lose_the_draft(
        &mut self,
        luck: &mut Rng,
        mut newest: Model,
        bad: &mut BTreeSet<String>,
        at: &mut BTreeMap<String, BTreeSet<String>>,
        held_by: &mut BTreeMap<String, Model>,
    ) -> Vec<String> {
        let file = D::answers_file(self.u);
        if luck.chance(2) {
            std::fs::write(&file, "damaged").unwrap();
            self.log.push("the draft is damaged".into());
        } else {
            std::fs::remove_file(&file).unwrap();
            self.log.push("the draft is deleted".into());
        }
        // Every kept version is damaged too: nothing is left but a fresh start.
        let kept = readable(self.u, bad);
        let none_left = !file.exists() && self.shape.as_mut().is_some_and(|s| s.chance(6));
        if none_left {
            for name in &kept {
                std::fs::write(D::versions_dir(&file).join(name), "damaged").unwrap();
                bad.insert(name.clone());
            }
            self.log.push("every kept version is damaged".into());
            newest = Model::new();
        } else if kept.len() > 1
            && luck.chance(3)
            && let Some(before_it) = held_by.get(&kept[kept.len() - 2])
        {
            let name = kept[kept.len() - 1].clone();
            std::fs::write(D::versions_dir(&file).join(&name), "damaged").unwrap();
            self.log.push(format!("{name} is damaged"));
            bad.insert(name);
            newest = before_it.clone();
        }
        let disk = std::mem::take(&mut self.m.disk);
        self.m = newest;
        self.m.disk = disk;
        self.m.lost = ["addresses".to_string(), "activities".to_string()].into();
        // A fresh draft before the `restore`: a `collect` of one file, or a `put`. A damaged
        // draft refuses both.
        if !file.exists() && (none_left || luck.chance(2)) {
            let there: Vec<usize> = (0..PATHS.len())
                .filter(|p| self.m.disk[*p].exists)
                .collect();
            if luck.chance(2) && !there.is_empty() {
                let p = there[luck.n(there.len() as u64) as usize];
                self.collect(usize::from(PATHS[p].0 > 0), &[p], false);
            } else {
                self.put(LISTS[luck.n(2) as usize].0, true);
            }
            let wrong = judge_state(self.u, &mut self.m, false, &[]);
            if !wrong.is_empty() {
                return wrong;
            }
        }
        for turn in 0..2 {
            if none_left {
                break;
            }
            if turn == 1 && luck.chance(2) {
                break;
            }
            let before = versions(self.u);
            let pick = readable(self.u, bad);
            let name = pick[luck.n(pick.len() as u64) as usize].clone();
            let (covered, model) = (self.m.covered.clone(), self.m.clone());
            self.m.keep_only_gone(self.u);
            let said = try_run(self.u, &["restore".to_string(), name.clone()]);
            self.log.push(format!("restore {name}"));
            if turn == 0 && !said.contains("with every file again") {
                return vec![
                    "restore does not say to collect every file again".into(),
                    said,
                ];
            }
            self.m.covered = at.get(&name).cloned().unwrap_or_default();
            for v in versions(self.u) {
                if !before.contains(&v) {
                    at.insert(v.clone(), covered.clone());
                    held_by.insert(v, model.clone());
                }
            }
            let wrong = judge_state(self.u, &mut self.m, false, &[]);
            if !wrong.is_empty() {
                return wrong;
            }
        }
        vec![]
    }

    fn fail(&self, seed: u64, mut wrong: Vec<String>) -> Option<String> {
        if wrong.is_empty() {
            return None;
        }
        wrong.insert(
            0,
            format!(
                "seed {seed}, {} steps:\n{}",
                self.log.len(),
                self.log.join("\n")
            ),
        );
        Some(wrong.join("\n"))
    }

    /// Does what the messages say: fix the files and collect them again, and `put` what
    /// still blocks. Nothing may block after that.
    fn follow(&mut self, never_put: bool) -> Vec<String> {
        if self.r.chance(2) {
            for kind in 0..2 {
                let picked: Vec<usize> = (0..PATHS.len())
                    .filter(|p| (PATHS[*p].0 == 0) == (kind == 0) && self.m.disk[*p].exists)
                    .collect();
                for &p in &picked {
                    if self.m.disk[p].rows.is_empty() {
                        let h = self.row();
                        self.m.disk[p].rows.push(h);
                    }
                    let d = &mut self.m.disk[p];
                    (d.form, d.blank) = (Form::Plain, false);
                    d.rows.iter_mut().for_each(|h| {
                        (h.bad, h.tail, h.part) = (false, 0, h.part % 2);
                    });
                }
                if !picked.is_empty() {
                    self.collect(kind, &picked, false);
                }
            }
            if self.u.join(CONTACT).exists() {
                let text = b"Email Address,Primary\nalex@example.com,Yes\n";
                let file = write_file(self.u, CONTACT, text);
                try_run(self.u, &["collect".into(), "linkedin".into(), file]);
                self.m.contact.clear();
            }
            let wrong = judge_state(self.u, &mut self.m, false, &[]);
            if !wrong.is_empty() {
                return wrong;
            }
            // With every file fixed and none gone, no `put` is needed.
            let (out, _) = answers(self.u);
            for list in ["addresses", "activities"] {
                let gone = (0..PATHS.len()).any(|p| {
                    LISTS[PATHS[p].0].0 == list
                        && !self.m.disk[p].exists
                        && !(self.m.known[p].is_empty() && self.m.whole[p].is_empty())
                });
                let open = self.m.older_open(list)
                    || self.m.lost.contains(list)
                    || !self.m.disagreements(list).is_empty()
                    || !(self.m).gone(list, &saved_list(self.u, list)).is_empty();
                if never_put && !gone && !open && held_for_files(&out, list) {
                    return vec![
                        format!("{list}: still blocks after the files are fixed"),
                        out,
                    ];
                }
            }
        }
        for list in ["addresses", "activities"] {
            if held(&answers(self.u).0, list) {
                self.put(list, true);
            }
        }
        let (out, _) = answers(self.u);
        if ["addresses", "activities"].iter().any(|l| held(&out, l)) {
            return vec!["still blocks after every named step".into(), out];
        }
        judge_state(self.u, &mut self.m, false, &[])
    }
}

/// One random history, judged after every step.
fn history(seed: u64, u: &Path) -> Option<String> {
    let mut h = History {
        u,
        r: Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1),
        m: Model::new(),
        next: 0,
        log: vec![],
        shape: (!FOUND.contains(&seed)).then(|| Rng(seed.wrapping_mul(0x6c07_8965_5851_f42d) | 1)),
    };
    let mut clean = true;
    let mut never_put = true;
    if h.r.chance(4) {
        h.start_from_main(FOUND.contains(&seed));
        clean = false;
        let wrong = judge_state(u, &mut h.m, clean, &[]);
        if !wrong.is_empty() {
            return h.fail(seed, wrong);
        }
    }
    // What the puts covered, in the draft each version keeps.
    let mut at: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    // The whole model of that draft, when the step that kept it kept only that one.
    let mut held_by: BTreeMap<String, Model> = BTreeMap::new();
    // Losing the draft has its own dice: the other steps of a seed stay as they are, and
    // the histories of `FOUND` stay whole.
    let mut luck = Rng(seed.wrapping_mul(0x2545_f491_4f6c_dd1d) | 1);
    // Versions that were damaged: no `restore` can read them.
    let mut bad: BTreeSet<String> = BTreeSet::new();
    for _ in 0..3 + h.r.n(6) {
        let before = versions(u);
        let covered = h.m.covered.clone();
        let model = h.m.clone();
        let mut rebuilt: Vec<&str> = vec![];
        // `collect-all` reads one kind after another: a version it keeps can hold the state
        // between two of them.
        let mut between = false;
        match h.r.n(12) {
            0 | 1 => {
                let list = LISTS[h.r.n(2) as usize].0;
                h.put(list, false);
                (clean, never_put) = (false, false);
            }
            2 if before.iter().any(|v| !bad.contains(v)) => {
                let pick: Vec<&String> = before.iter().filter(|v| !bad.contains(*v)).collect();
                let name = pick[h.r.n(pick.len() as u64) as usize].clone();
                h.m.keep_only_gone(u);
                try_run(u, &["restore".to_string(), name.clone()]);
                h.m.covered = at.get(&name).cloned().unwrap_or_default();
                clean = false;
                h.log.push(format!("restore {name}"));
            }
            3 => (rebuilt, between) = (h.collect_all(), true),
            _ => {
                let kind = h.r.n(2) as usize;
                let mine: Vec<usize> = (0..PATHS.len())
                    .filter(|p| (PATHS[*p].0 == 0) == (kind == 0))
                    .collect();
                let mut picked: Vec<usize> = vec![];
                for _ in 0..1 + h.r.n(3) {
                    let p = mine[h.r.n(mine.len() as u64) as usize];
                    if !picked.contains(&p) {
                        picked.push(p);
                    }
                }
                for &p in &picked {
                    h.edit(p, &picked);
                }
                let contact = kind == 1 && h.r.chance(3);
                h.collect(kind, &picked, contact);
                rebuilt.push(LISTS[PATHS[mine[0]].0].0);
            }
        }
        let new: Vec<String> = versions(u)
            .into_iter()
            .filter(|v| !before.contains(v))
            .collect();
        if let [one] = &new[..]
            && !between
        {
            held_by.insert(one.clone(), model);
        }
        for v in new {
            at.insert(v, covered.clone());
        }
        let wrong = judge_state(u, &mut h.m, clean, &rebuilt);
        if !wrong.is_empty() {
            return h.fail(seed, wrong);
        }
        let newest = readable(u, &bad)
            .pop()
            .and_then(|v| held_by.get(&v).cloned());
        if let Some(newest) = newest
            && !FOUND.contains(&seed)
            && D::answers_file(u).exists()
            && luck.chance(6)
        {
            clean = false;
            let wrong = h.lose_the_draft(&mut luck, newest, &mut bad, &mut at, &mut held_by);
            if !wrong.is_empty() {
                return h.fail(seed, wrong);
            }
        }
    }
    // The fresh draft after a loss can have had a `put`, which a later `restore` took back.
    let never_put = never_put && !h.log.iter().any(|l| l.starts_with("put "));
    let wrong = h.follow(never_put);
    h.fail(seed, wrong)
}

/// Histories a review found by number: an older reading of a file came back.
const FOUND: [u64; 2] = [700_268, 700_667];

#[test]
fn no_row_is_lost_and_no_block_stays_in_any_history() {
    // `PAPERBEAVER_FIRST_HISTORY=700001` runs 1,000 others.
    let first = std::env::var("PAPERBEAVER_FIRST_HISTORY")
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(1);
    let mut seeds: Vec<u64> = (first..first + 1000).chain(FOUND).collect();
    seeds.sort();
    seeds.dedup();
    let mut bad = many_of(&seeds, history);
    // The shortest history first.
    bad.sort_by_key(String::len);
    none_fail(&bad, seeds.len() as u64, "histories");
}

// ---- histories of single actions ----
// Each step is one thing the owner does to one list. The model knows what it did, so the
// action alone says what must be named: a removed or a shortened row, until it is back or a
// `put`. It copies no rule of the engine.

/// A row as the owner means it. Months count from 2000; `to` of None is the present.
#[derive(Clone)]
struct Stay {
    place: u64,
    /// 0: nothing left out. 1: no street, or no company. 2: no city (homes only).
    blank: u64,
    from: u64,
    to: Option<u64>,
}

impl Stay {
    fn ymd(month: u64, last: bool) -> String {
        let (y, m) = (2000 + (month / 12) as i32, (month % 12) as u32 + 1);
        let first = NaiveDate::from_ymd_opt(y, m, 1).unwrap();
        match last {
            true => (first + chrono::Months::new(1)).pred_opt().unwrap(),
            false => first,
        }
        .to_string()
    }
    /// The days as `answers` names them.
    fn days(&self, open: &str) -> String {
        let to = self.to.map_or(open.to_string(), |m| Stay::ymd(m, true));
        format!("{} to {to}", Stay::ymd(self.from, false))
    }
    fn csv(&self, job: bool) -> String {
        let p = self.place;
        if job {
            let month = |m: u64| format!("{} {}", &EN[(m % 12) as usize][..3], 2000 + m / 12);
            let company = match self.blank {
                0 => format!("Corp {p}"),
                _ => String::new(),
            };
            let to = self.to.map_or(String::new(), month);
            return format!("{company},Role {p},,{},{to}\n", month(self.from));
        }
        let street = match self.blank {
            1 => String::new(),
            _ => format!("{p} Test Street"),
        };
        let city = match self.blank {
            2 => String::new(),
            _ => format!("Town{p}"),
        };
        let to = self
            .to
            .map_or("present".to_string(), |m| Stay::ymd(m, true));
        format!(
            "{},{to},{street},{city},Canada\n",
            Stay::ymd(self.from, false)
        )
    }
}

#[derive(Default)]
struct Owner {
    rows: Vec<Stay>,
    /// Rows that must be named.
    named: Vec<Stay>,
    /// Rows that a step replaced with a similar one: nothing is checked about them.
    unknown: Vec<Stay>,
    /// The list is the owner's own, from a `put`: no file changes it.
    by_put: bool,
}

impl Owner {
    /// A row at `place` was written: it may or may not stand for one named there before.
    fn wrote(&mut self, place: u64) {
        let (same, rest) = std::mem::take(&mut self.named)
            .into_iter()
            .partition(|x| x.place == place);
        self.named = rest;
        let same: Vec<Stay> = same;
        self.unknown.extend(same);
    }

    /// One action. Returns its name, or None when it does not fit the rows.
    fn act(&mut self, r: &mut Rng, places: &mut u64, used: &mut BTreeSet<String>) -> Option<&str> {
        // The first row stays as it is: a file with no row changes nothing.
        let only = self.rows.len() < 2;
        let i = if only {
            0
        } else {
            1 + r.n(self.rows.len() as u64 - 1) as usize
        };
        let old = self.rows[i].clone();
        let mut new = old.clone();
        let fresh = |s: &Stay, used: &mut BTreeSet<String>| used.insert(s.days("present"));
        // With only that row left, the one action is to add a row.
        match if only { 5 } else { r.n(9) } {
            0 => {
                self.rows.remove(i);
                self.named.push(old);
                Some("remove")
            }
            1 => {
                new.to = Some(old.to.filter(|to| *to > old.from)? - 1);
                fresh(&new, used).then_some(())?;
                self.wrote(old.place);
                self.rows[i] = new;
                self.named.push(old);
                Some("cut shorter")
            }
            2 => {
                new.from = old.from.checked_sub(1 + r.n(3))?;
                new.to = old.to.map(|to| to + r.n(3));
                fresh(&new, used).then_some(())?;
                self.wrote(old.place);
                self.rows[i] = new;
                Some("make longer")
            }
            3 => {
                old.to.is_none().then_some(())?;
                new.to = Some(old.from + r.n(40));
                fresh(&new, used).then_some(())?;
                self.wrote(old.place);
                self.rows[i] = new;
                Some("give an end")
            }
            4 => {
                (old.blank != 0).then_some(())?;
                new.blank = 0;
                self.wrote(old.place);
                self.rows[i] = new;
                Some("fill a blank")
            }
            5 => {
                // A new place, a neighbour that shares days, or the same start at one place.
                let mut add = self.stay(r, places);
                match r.n(3) {
                    0 => (add.place, add.from, add.to) = (old.place, old.to?, Some(old.to? + 7)),
                    1 => {
                        (add.place, add.from) = (old.place, old.from);
                        add.to = Some(old.from + 1 + r.n(30));
                    }
                    _ => {}
                }
                fresh(&add, used).then_some(())?;
                self.wrote(add.place);
                self.rows.push(add);
                Some("add a row")
            }
            6 => Some("save again"),
            7 => {
                new.from = old.from + 1;
                new.to = old.to.map(|to| to + 1);
                fresh(&new, used).then_some(())?;
                self.wrote(old.place);
                self.rows[i] = new;
                self.unknown.push(old);
                Some("remove and add a similar row")
            }
            _ => {
                let back = self.named.pop()?;
                self.wrote(back.place);
                self.rows.push(back);
                Some("put a row back")
            }
        }
    }

    fn stay(&self, r: &mut Rng, places: &mut u64) -> Stay {
        *places += 1;
        let from = 24 + r.n(240);
        Stay {
            place: *places,
            blank: r.n(5).saturating_sub(2),
            from,
            to: (!r.chance(3)).then(|| from + r.n(36)),
        }
    }
}

fn write_list(u: &Path, list: usize, o: &Owner) -> String {
    let job = list == 1;
    let head = match job {
        true => "Company Name,Title,Location,Started On,Finished On\n",
        false => "from,to,address,city,country\n",
    };
    let rows: String = o.rows.iter().map(|x| x.csv(job)).collect();
    let (kind, name) = [("leases", "leases.csv"), ("linkedin", "Positions.csv")][list];
    collect(u, kind, &[(name, &format!("{head}{rows}"))])
}

/// `put` of a whole list: the only way to a row with no `to` at all.
fn put_list(u: &Path, list: usize, o: &Owner) {
    let rows: Vec<Value> = o
        .rows
        .iter()
        .map(|x| {
            let p = x.place;
            let mut row = json!({"from": Stay::ymd(x.from, false)});
            if let Some(to) = x.to {
                row["to"] = json!(Stay::ymd(to, true));
            }
            if list == 1 {
                row["what"] = json!(format!("work: Role {p}"));
                if x.blank == 0 {
                    row["organization"] = json!(format!("Corp {p}"));
                }
            } else {
                row["country"] = json!("Canada");
                if x.blank != 1 {
                    row["address"] = json!(format!("{p} Test Street"));
                }
                if x.blank != 2 {
                    row["city"] = json!(format!("Town{p}"));
                }
            }
            row
        })
        .collect();
    let name = ["addresses", "activities"][list];
    let toml = D::to_toml(&A::Answers::from_iter([(name.to_string(), json!(rows))]));
    put(u, &toml);
}

fn actions(seed: u64, u: &Path) -> Option<String> {
    let mut r = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let (mut places, mut used) = (0, BTreeSet::new());
    let mut owners = [Owner::default(), Owner::default()];
    let mut log = vec![];
    for (list, o) in owners.iter_mut().enumerate() {
        while o.rows.len() < 2 + r.n(3) as usize {
            let mut add = o.stay(&mut r, &mut places);
            if list == 0 {
                add.blank = add.blank.min(2);
            } else {
                add.blank = add.blank.min(1);
            }
            if used.insert(add.days("present")) {
                o.rows.push(add);
            }
        }
        o.by_put = r.chance(4);
        match o.by_put {
            true => put_list(u, list, o),
            false => _ = write_list(u, list, o),
        }
    }
    let loss = !owners.iter().any(|o| o.by_put);
    for step in 0..8 {
        let list = r.n(2) as usize;
        let o = &mut owners[list];
        if loss && step > 1 && r.chance(6) {
            lose(u);
            log.push("the draft is lost; collect both".to_string());
            for (list, o) in owners.iter_mut().enumerate() {
                // Every row is new after a loss, so a sibling may stand for a named one.
                let places: Vec<u64> = o.rows.iter().map(|x| x.place).collect();
                places.into_iter().for_each(|p| o.wrote(p));
                write_list(u, list, o);
            }
        } else if o.by_put {
            // A file read changes nothing in an owner's list.
            write_list(u, list, o);
            log.push(format!("{list}: collect after a put"));
        } else {
            let Some(done) = o.act(&mut r, &mut places, &mut used) else {
                continue;
            };
            let done = done.to_string();
            write_list(u, list, o);
            let rows: String = o.rows.iter().map(|x| x.csv(list == 1)).collect();
            log.push(format!("{list}: {done}\n{rows}"));
        }
        let out = answers(u).0;
        for (list, o) in owners.iter().enumerate() {
            let name = ["addresses", "activities"][list];
            let got = named_gone(&out, name);
            let must: BTreeSet<String> = o.named.iter().map(|x| x.days("present")).collect();
            let may: BTreeSet<String> = o.unknown.iter().map(|x| x.days("present")).collect();
            let missed: Vec<&String> = must.difference(&got).collect();
            let wrong: Vec<&String> = got
                .difference(&must)
                .filter(|x| !may.contains(*x))
                .collect();
            if !missed.is_empty() || !wrong.is_empty() {
                return Some(format!(
                    "seed {seed}: {name}: not named {missed:?}, wrongly named {wrong:?}\n{}\n{out}",
                    log.join("\n")
                ));
            }
        }
    }
    put_lists(u);
    let out = answers(u).0;
    let left = out.contains("not in your list any more");
    left.then(|| {
        format!(
            "seed {seed}: a `put` leaves a removed row\n{}\n{out}",
            log.join("\n")
        )
    })
}

#[test]
fn each_removed_row_is_named_until_a_put_and_nothing_else_is() {
    let bad = many(300, actions);
    none_fail(&bad, 300, "histories of single actions");
}

/// The saved lists and the named rows of a draft.
fn lists_and_named(u: &Path) -> (Value, Value, Vec<String>) {
    let d = draft(u);
    let mut fails: Vec<String> = answers(u)
        .0
        .lines()
        .filter(|l| l.contains("not read") || l.contains("do not agree"))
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

// ---- the second review ----

/// A list the owner types: it answers what was read until now.
fn put_home(u: &Path) {
    put(
        u,
        "[[addresses]]\nfrom = \"2019-01-01\"\nto = \"present\"\ncountry = \"Canada\"\n",
    );
}
fn put_job(u: &Path) {
    put(
        u,
        "[[activities]]\nfrom = \"2019-01-01\"\nto = \"present\"\nwhat = \"Developer\"\n",
    );
}
fn collect_bytes(u: &Path, kind: &str, name: &str, bytes: &[u8]) -> String {
    let file = write_file(u, name, bytes);
    try_run(u, &["collect".to_string(), kind.to_string(), file])
}

/// The first bad file is answered by a `put`. Another one at the same path is not.
fn another_bad_file_is_open_again(tag: &str, first: &[u8], second: &[u8]) {
    for (kind, name, list) in [
        ("leases", "l.csv", "addresses"),
        ("linkedin", "Positions.csv", "activities"),
    ] {
        let u = user(&format!("{tag}-{kind}"));
        collect_bytes(&u, kind, name, first);
        if kind == "leases" {
            put_home(&u);
        } else {
            put_job(&u);
        }
        let (out, _) = answers(&u);
        assert!(!held(&out, list), "{tag}: {out}");
        collect_bytes(&u, kind, name, first);
        let (out, _) = answers(&u);
        assert!(!held(&out, list), "{tag}, the same file: {out}");
        collect_bytes(&u, kind, name, second);
        let (out, _) = answers(&u);
        assert!(held(&out, list) && out.contains(name), "{tag}: {out}");
    }
}

#[test]
fn another_file_with_no_column_names_is_open_again() {
    another_bad_file_is_open_again(
        "headless",
        b"2019-01-01,present,1 Example Street,Toronto,Canada\n",
        b"2024-01-01,2025-03-01,9 Sample Avenue,Town,Freedonia\n",
    );
}

#[test]
fn another_file_that_is_not_utf8_is_open_again() {
    another_bad_file_is_open_again("utf16-twice", &utf16("Canada"), &utf16("Freedonia"));
}

#[test]
fn another_line_above_the_column_names_is_open_again() {
    let file = |line: &str| {
        format!(
            "{line}\nfrom,to,country,Started On,Finished On\n2019-01-01,present,Canada,Jan 2019,\n"
        )
    };
    another_bad_file_is_open_again(
        "above",
        file("My homes").as_bytes(),
        file("2024-01-01 to 2025-03-01 9 Sample Avenue Freedonia").as_bytes(),
    );
}

#[test]
fn another_file_with_no_readable_row_is_open_again() {
    another_bad_file_is_open_again(
        "no-row",
        b"Home list\n",
        b"2024-01-01 to 2025-03-01 Freedonia\n",
    );
}

const JOB_HEAD: &str = "Company Name,Title,Location,Started On,Finished On\n";

#[test]
fn two_files_that_give_one_job_with_other_days_are_both_named() {
    let u = user("two-exports");
    let old = format!("{JOB_HEAD}Example Corp,Developer,\"Toronto, Canada\",Jan 2019,\n");
    let new = format!(
        "{JOB_HEAD}Example Corp,Developer,\"Toronto, Canada\",Jan 2019,Nov 2025\nNew Corp,Developer,,Dec 2025,\n"
    );
    collect_bytes(&u, "linkedin", "e1/Positions.csv", old.as_bytes());
    collect_bytes(&u, "linkedin", "e2/Positions.csv", new.as_bytes());
    let (out, code) = answers(&u);
    assert!(code != 0 && held(&out, "activities"), "{out}");
    for words in [
        "2019-01-01 to present",
        "2019-01-01 to 2025-11-30",
        "Positions.csv row 2",
    ] {
        assert!(out.contains(words), "{words}: {out}");
    }
    // One file is read again and they agree. The row that only it had leaves the list, and the
    // row of the other file was there before: it does not stand in.
    collect_bytes(&u, "linkedin", "e1/Positions.csv", new.as_bytes());
    let (out, _) = answers(&u);
    let gone = "activities: these rows are not in your list any more: 2019-01-01 to present";
    assert!(
        out.contains(gone) && !out.contains("Positions.csv row 2"),
        "{out}"
    );
    put_lists(&u);
    let (out, _) = answers(&u);
    assert!(!held(&out, "activities"), "{out}");
}

#[test]
fn two_files_that_disagree_about_a_home_block_until_a_put() {
    let u = user("two-homes");
    let head = "from,to,address,city,country,postal_code\n";
    let home = "9 Sample Avenue,Town,Freedonia";
    let one = format!("{head}2024-01-01,2025-03-01,{home},\n");
    let two = format!("{head}2024-01-01,2024-02-01,{home},\n");
    collect(&u, "leases", &[("one.csv", &one)]);
    collect(&u, "leases", &[("one-fixed.csv", &two)]);
    let (out, _) = answers(&u);
    assert!(
        held(&out, "addresses")
            && out.contains("one.csv row 2")
            && out.contains("one-fixed.csv row 2"),
        "{out}"
    );
    let (police, _) = run(&u, &["police"]);
    assert!(
        !police.contains("certificate needed") || police.contains("not final"),
        "{police}"
    );
    put_home(&u);
    let (out, _) = answers(&u);
    assert!(!held(&out, "addresses"), "{out}");
}

#[test]
fn a_later_stay_at_one_home_is_fine_and_a_postal_code_does_not_hide_a_home() {
    let head = "from,to,address,city,country,postal_code\n";
    let home = "1 Example Street,Toronto,Canada";
    for (tag, first, second, blocks) in [
        ("back", "2019-01-01,2019-12-31", "2021-01-01,present", false),
        // Until issue #80 this blocked; a code in one file only is the same home.
        ("postal", "2019-01-01,present", "2019-01-01,present", false),
        ("codes", "2019-01-01,present", "2019-01-01,present", true),
    ] {
        let other = if tag == "codes" { "B2B 2B2" } else { "" };
        let u = user(tag);
        collect(
            &u,
            "leases",
            &[("a.csv", &format!("{head}{first},{home},{other}\n"))],
        );
        collect(
            &u,
            "leases",
            &[("b.csv", &format!("{head}{second},{home},A1A 1A1\n"))],
        );
        let (out, _) = answers(&u);
        assert_eq!(held(&out, "addresses"), blocks, "{tag}: {out}");
    }
}

#[test]
fn a_put_clears_a_main_draft_after_a_contact_file_failed_and_was_fixed() {
    let u = user("contact-main");
    collect(&u, "linkedin", &[("Positions.csv", JOBS)]);
    let file = D::answers_file(&u);
    let mut a = D::read_answers(&file).unwrap();
    a.remove("_files");
    a.remove("_files_for");
    D::write_answers(&file, &a).unwrap();
    collect_bytes(
        &u,
        "linkedin",
        "Email Addresses.csv",
        &utf16("Email Address\n"),
    );
    collect(
        &u,
        "linkedin",
        &[(
            "Email Addresses.csv",
            "Email Address,Primary\nalex@example.com,Yes\n",
        )],
    );
    put_job(&u);
    let (out, _) = answers(&u);
    assert!(!held(&out, "activities"), "{out}");
}

#[test]
fn a_damaged_or_missing_record_of_the_files_blocks_until_a_put() {
    for (tag, damage) in [
        ("missing", None),
        ("wrong-type", Some(json!("x"))),
        ("empty", Some(json!({}))),
    ] {
        let u = user(&format!("record-{tag}"));
        // An owner's list with an open row beside it.
        put_home(&u);
        collect(&u, "leases", &[("leases.csv", LEASES_BAD)]);
        let file = D::answers_file(&u);
        let mut a = D::read_answers(&file).unwrap();
        a.remove("_files");
        if let Some(v) = damage {
            a.insert("_files".into(), v);
        }
        D::write_answers(&file, &a).unwrap();
        let (out, code) = answers(&u);
        assert!(code != 0 && held(&out, "addresses"), "{tag}: {out}");
        // A collect does not clear it.
        collect(&u, "leases", &[("leases.csv", LEASES)]);
        let (out, _) = answers(&u);
        assert!(out.contains("record of your leases files"), "{tag}: {out}");
        put_home(&u);
        let (out, _) = answers(&u);
        assert!(
            !held(&out, "addresses") && !held(&out, "activities"),
            "{tag}: {out}"
        );
    }
}

#[test]
fn a_fixed_contact_file_no_longer_blocks() {
    let u = user("contact-fixed");
    collect_bytes(&u, "linkedin", "src/PhoneNumbers.csv", &utf16("Number\n"));
    let (out, _) = answers(&u);
    assert!(held(&out, "activities"), "{out}");
    collect(
        &u,
        "linkedin",
        &[("PhoneNumbers.csv", "Number,Type\n+1 555 010 0000,Mobile\n")],
    );
    let (out, _) = answers(&u);
    assert!(!held(&out, "activities"), "{out}");
}

#[test]
fn collect_all_reads_the_kinds_after_a_file_with_no_readable_row() {
    let u = user("all-after");
    write_file(&u, "all/leases.csv", b"Home list\n");
    write_file(&u, "all/Positions.csv", JOBS.as_bytes());
    let dir = u.join("all").to_string_lossy().to_string();
    let said = try_run(&u, &["collect-all".to_string(), dir]);
    assert_eq!(
        draft(&u)["activities"].as_array().unwrap().len(),
        1,
        "{said}"
    );
}

#[test]
fn no_output_shows_the_folder_of_a_file() {
    let u = user("folders");
    let folder = "Secret-Folder-Name";
    let mut said = collect_bytes(
        &u,
        "leases",
        &format!("{folder}/leases.csv"),
        LEASES_BAD.as_bytes(),
    );
    said += &collect_bytes(&u, "leases", &format!("{folder}/utf.csv"), &utf16("x"));
    // Two files that disagree, so the message with both rows is printed too.
    for (name, to) in [("one.csv", "2025-03-01"), ("two.csv", "2024-02-01")] {
        let text = format!(
            "from,to,address,city,country,postal_code\n2024-01-01,{to},9 Sample Avenue,Town,Freedonia,\n"
        );
        said += &collect_bytes(&u, "leases", &format!("{folder}/{name}"), text.as_bytes());
    }
    for args in [
        &["answers"][..],
        &["show"],
        &["status"],
        &["police"],
        &["questions"],
    ] {
        said += &try_run(&u, &args.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    }
    assert!(said.contains("leases.csv row 3"), "{said}");
    assert!(said.contains("two.csv row 2"), "{said}");
    assert!(!said.contains(folder), "{said}");
}

#[test]
fn show_leaves_out_the_record_of_the_files() {
    let u = user("show-record");
    collect(&u, "leases", &[("leases.csv", LEASES_BAD)]);
    let (shown, _) = run(&u, &["show"]);
    assert!(!shown.contains("_files"), "{shown}");
}

#[test]
fn a_row_with_another_country_is_not_in_your_list() {
    let u = user("country");
    put_home(&u);
    collect(
        &u,
        "leases",
        &[(
            "leases.csv",
            "from,to,country\n2019-01-01,present,Freedonia\n",
        )],
    );
    let (out, _) = answers(&u);
    assert!(
        out.contains("leases.csv row 2") && out.contains("not in your list"),
        "{out}"
    );
}

fn page(u: &Path) -> String {
    use paperbeaver::paperwork::citizenship::evidence::{EvidenceInput, evidence_page};
    let answers = draft(u);
    let rows = D::status(&answers, TODAY);
    let coverage = D::coverage(&rows);
    evidence_page(&EvidenceInput {
        answers: &answers,
        rows: &rows,
        coverage: &coverage,
        police: paperbeaver::paperwork::citizenship::answers::Police {
            need: vec![],
            unknown: Some("cannot tell".into()),
        },
        images: &[],
        today: TODAY,
    })
}

#[test]
fn the_evidence_page_says_police_is_not_final_while_a_home_row_is_open() {
    let u = user("page");
    collect(&u, "leases", &[("leases.csv", LEASES)]);
    assert!(!page(&u).contains("Not final"));
    collect(&u, "leases", &[("abroad.csv", ABROAD_OPEN)]);
    assert!(page(&u).contains("Not final"));
}

#[test]
fn a_refused_collect_names_its_reason_and_a_pdf_is_not_called_a_csv() {
    for (tag, bytes, word) in [
        ("pdf", &b"%PDF-1.7\n\xe2\xe3\n"[..], "a PDF, not a CSV file"),
        (
            "zip",
            &b"PK\x03\x04\x14\x00\xff"[..],
            "a ZIP or spreadsheet file",
        ),
        ("latin", &b"Caf\xe9\n"[..], "save it as UTF-8 CSV"),
    ] {
        let u = user(&format!("reason-{tag}"));
        let said = collect_bytes(&u, "leases", "lease-2019.pdf", bytes);
        assert!(
            said.contains("no readable row") && said.contains(word),
            "{said}"
        );
        assert_eq!(
            said.contains("save it as UTF-8 CSV"),
            tag == "latin",
            "{said}"
        );
    }
}

/// #52 names every passed day of an answered stay that no trip covers. #35 keeps a file that
/// cannot be read open. Both hold together, also after a `restore`.
#[test]
fn a_put_stay_stays_named_when_a_file_that_cannot_be_read_arrives() {
    let u = user("put-then-unread");
    // Two stays that touch, and a `put` that leaves out the day they share and the next.
    let stays = "start,end,city,country\n2025-03-01,2025-03-10,Paris,France\n2025-03-10,2025-03-20,Rome,Italy\n";
    collect(&u, "nomads", &[("trips.csv", stays)]);
    put(
        &u,
        "[[trips]]\nleft = \"2025-03-01\"\nreturned = \"2025-03-09\"\ncountry = \"France\"\n\
         [[trips]]\nleft = \"2025-03-11\"\nreturned = \"2025-03-20\"\ncountry = \"Italy\"\n",
    );
    collect(&u, "leases", &[("leases.csv", LEASES)]);
    let before = versions(&u);
    collect_bytes(&u, "leases", "src/old-home.csv", &utf16(LEASES));
    let both = |out: &str| {
        assert!(
            out.contains("no trip of your `put` covers these days")
                && out.contains("2025-03-09 to 2025-03-11"),
            "{out}"
        );
        assert!(
            held(out, "addresses") && out.contains("old-home.csv"),
            "{out}"
        );
    };
    both(&answers(&u).0);
    // Made before the lease collect: it holds the `put` and no lease record.
    let older = before
        .iter()
        .max()
        .expect("a version from before the leases");
    run(&u, &["restore", older]);
    both(&answers(&u).0);
}

// ---- restore: each file keeps one reading, the newest ----

const CANADA: &str = "2019-01-01,present,1 Example Street,Toronto,Canada,A1A 1A1";
const SHORT: &str = "2024-01-10,2024-02-10,9 Sample Avenue,Town,Freedonia,";
const LONG: &str = "2024-01-10,2024-03-20,9 Sample Avenue,Town,Freedonia,";
const BAD: &str = "2024-01-10,now,9 Sample Avenue,Town,Freedonia,";
const OLD_HOME: &str = "2015-01-01,2015-06-30,3 Old Road,Town,Canada,";

fn leases(rows: &[&str]) -> String {
    format!(
        "from,to,address,city,country,postal_code\n{}\n",
        rows.join("\n")
    )
}
/// Runs a step and returns the version it kept: the draft as it was before.
fn kept_before(u: &Path, step: impl FnOnce()) -> String {
    let before = versions(u);
    step();
    versions(u)
        .into_iter()
        .find(|v| !before.contains(v))
        .expect("a kept version")
}
/// The end days of the saved rows where `key` is `value`.
fn ends(u: &Path, list: &str, key: &str, value: &str) -> Vec<String> {
    let mut out: Vec<String> = draft(u)[list]
        .as_array()
        .unwrap()
        .iter()
        .filter(|v| v[key] == json!(value))
        .map(|v| v["to"].as_str().unwrap().to_string())
        .collect();
    out.sort();
    out
}
fn sample_ends(u: &Path) -> Vec<String> {
    ends(u, "addresses", "address", "9 Sample Avenue")
}
/// The home list, ready, then one `leases.csv` read as `first` and again as `second`.
/// Returns the version from between the two.
fn read_twice(u: &Path, first: &[&str], second: &[&str]) -> String {
    ready_but_for_the_lists(u);
    collect(u, "linkedin", &[("Positions.csv", JOBS)]);
    collect(u, "leases", &[("leases.csv", &leases(first))]);
    kept_before(u, || {
        collect(u, "leases", &[("leases.csv", &leases(second))]);
    })
}
fn another_file(u: &Path) {
    collect(u, "leases", &[("old-homes.csv", &leases(&[OLD_HOME]))]);
}

#[test]
fn after_a_restore_an_old_row_of_a_file_does_not_come_back() {
    let u = user("restore-old-row");
    let v = read_twice(&u, &[CANADA, SHORT], &[CANADA, LONG]);
    run(&u, &["restore", &v]);
    let (out, _) = answers(&u);
    assert!(
        held(&out, "addresses") && out.contains("2024-03-20"),
        "{out}"
    );
    another_file(&u);
    assert_eq!(sample_ends(&u), ["2024-03-20"]);
    let (out, code) = answers(&u);
    assert_eq!(code, 0, "{out}");
}

#[test]
fn a_restore_that_is_undone_brings_no_old_row_back() {
    let u = user("restore-back");
    let v = read_twice(&u, &[CANADA, SHORT], &[CANADA, LONG]);
    let back = kept_before(&u, || {
        run(&u, &["restore", &v]);
    });
    run(&u, &["restore", &back]);
    another_file(&u);
    assert_eq!(sample_ends(&u), ["2024-03-20"]);
}

#[test]
fn a_row_deleted_from_its_file_does_not_come_back_after_restores() {
    let u = user("restore-deleted");
    let v = read_twice(&u, &[CANADA, SHORT], &[CANADA]);
    let back = kept_before(&u, || {
        run(&u, &["restore", &v]);
    });
    run(&u, &["restore", &back]);
    another_file(&u);
    assert_eq!(sample_ends(&u), Vec::<String>::new());
}

#[test]
fn a_newer_linkedin_export_at_one_path_stays_the_only_one_after_restores() {
    let u = user("restore-linkedin");
    let newer = "Company Name,Title,Location,Started On,Finished On\nExample Corp,Developer,\"Toronto, Canada\",Jan 2019,Mar 2024\n";
    let other = "Company Name,Title,Location,Started On,Finished On\nSample Ltd,Developer,\"Toronto, Canada\",Apr 2024,\n";
    collect(&u, "linkedin", &[("Positions.csv", JOBS)]);
    let v = kept_before(&u, || {
        collect(&u, "linkedin", &[("Positions.csv", newer)]);
    });
    let back = kept_before(&u, || {
        run(&u, &["restore", &v]);
    });
    run(&u, &["restore", &back]);
    collect(&u, "linkedin", &[("Positions (1).csv", other)]);
    assert_eq!(
        ends(&u, "activities", "organization", "Example Corp"),
        ["2024-03-31"]
    );
}

#[test]
fn a_restore_does_not_hide_two_files_that_disagree() {
    let u = user("restore-disagree");
    ready_but_for_the_lists(&u);
    collect(&u, "leases", &[("one.csv", &leases(&[SHORT]))]);
    collect(&u, "leases", &[("two.csv", &leases(&[SHORT]))]);
    let v = kept_before(&u, || {
        collect(&u, "leases", &[("two.csv", &leases(&[LONG]))]);
    });
    let both = |out: &str| {
        assert!(
            out.contains("do not agree")
                && out.contains("2024-02-10")
                && out.contains("2024-03-20"),
            "{out}"
        );
    };
    both(&answers(&u).0);
    run(&u, &["restore", &v]);
    both(&answers(&u).0);
    another_file(&u);
    both(&answers(&u).0);
}

/// A draft as `main` writes it: the list, and no record of the files.
fn as_main_writes_it(u: &Path) {
    let file = D::answers_file(u);
    let mut a = D::read_answers(&file).unwrap();
    a.remove("_files");
    a.remove("_files_for");
    D::write_answers(&file, &a).unwrap();
}

#[test]
fn a_home_that_main_saved_stays_named_after_a_restore() {
    let u = user("restore-main-home");
    ready_but_for_the_lists(&u);
    let v = kept_before(&u, || {
        collect_bytes(
            &u,
            "leases",
            "old/leases.csv",
            leases(&[CANADA, SHORT]).as_bytes(),
        );
    });
    as_main_writes_it(&u);
    let canada = leases(&[CANADA]);
    collect_bytes(&u, "leases", "new/leases.csv", canada.as_bytes());
    let named_days = |u: &Path| {
        let (out, code) = answers(u);
        assert!(
            code != 0 && out.contains("2024-01-10 to 2024-02-10"),
            "{out}"
        );
    };
    named_days(&u);
    run(&u, &["restore", &v]);
    collect_bytes(&u, "leases", "new/leases.csv", canada.as_bytes());
    named_days(&u);
    let (police, _) = run(&u, &["police"]);
    assert!(police.contains("not final"), "{police}");
}

#[test]
fn restore_keeps_the_newest_unread_rows_of_a_known_file() {
    // Each second reading adds a home, so `collect` keeps the version from before it.
    // The newest reading has a row that is not read: it stays named.
    let u = user("restore-unread");
    let v = read_twice(&u, &[CANADA], &[CANADA, OLD_HOME, BAD]);
    run(&u, &["restore", &v]);
    let (out, _) = answers(&u);
    assert!(
        out.contains("leases.csv row 4 (no end date it can read)"),
        "{out}"
    );
    // The newest reading has no such row: the older one does not come back.
    let u = user("restore-fixed");
    let v = read_twice(&u, &[CANADA, BAD], &[CANADA, OLD_HOME]);
    run(&u, &["restore", &v]);
    let (out, _) = answers(&u);
    assert!(!out.contains("no end date it can read"), "{out}");
}

#[test]
fn a_restore_that_takes_back_a_put_reopens_a_damaged_record() {
    let u = user("restore-lost");
    ready_but_for_the_lists(&u);
    collect(&u, "leases", &[("leases.csv", &leases(&[CANADA, BAD]))]);
    let intact = kept_before(&u, || put_job(&u));
    let file = D::answers_file(&u);
    let mut a = D::read_answers(&file).unwrap();
    a.remove("_files");
    D::write_answers(&file, &a).unwrap();
    another_file(&u);
    put_home(&u);
    let (out, _) = answers(&u);
    assert!(!held(&out, "addresses"), "{out}");
    let answered = kept_before(&u, || {
        run(&u, &["restore", &intact]);
    });
    let (out, _) = answers(&u);
    assert!(out.contains("record of your leases files"), "{out}");
    // Back to the draft with that `put`: it answers again.
    run(&u, &["restore", &answered]);
    let (out, _) = answers(&u);
    assert!(!held(&out, "addresses"), "{out}");
}

#[test]
fn two_rows_that_look_alike_are_told_apart_by_what_differs() {
    let u = user("what-differs");
    // Until issue #80 the second row had no postal code. That is now the same home.
    let plain = CANADA.replace("Toronto", "").replace("A1A 1A1", "B2B 2B2");
    collect_bytes(&u, "leases", "one/leases.csv", leases(&[CANADA]).as_bytes());
    collect_bytes(&u, "leases", "two/leases.csv", leases(&[&plain]).as_bytes());
    let (out, _) = answers(&u);
    assert!(
        out.contains("row 2 (2019-01-01 to present, city \"Toronto\", postal_code \"A1A 1A1\")")
            && out.contains("row 2 (2019-01-01 to present, no city, postal_code \"B2B 2B2\")"),
        "{out}"
    );
    let u = user("what-differs-title");
    let other = JOBS.replace("Developer", "Lead");
    collect_bytes(&u, "linkedin", "one/Positions.csv", JOBS.as_bytes());
    collect_bytes(&u, "linkedin", "two/Positions.csv", other.as_bytes());
    let (out, _) = answers(&u);
    assert!(
        out.contains("what \"Developer\"") && out.contains("what \"Lead\""),
        "{out}"
    );
}

#[test]
fn a_file_that_cannot_be_opened_is_named_without_its_folder() {
    let u = user("no-open");
    let folder = u.join("secret-folder");
    std::fs::create_dir_all(folder.join("leases-x.csv")).unwrap();
    std::fs::create_dir_all(folder.join("nomads.csv")).unwrap();
    let dir = folder.to_string_lossy().to_string();
    for args in [
        vec!["collect-all".to_string(), dir.clone()],
        vec![
            "collect".to_string(),
            "nomads".to_string(),
            folder.join("nomads.csv").to_string_lossy().to_string(),
        ],
    ] {
        let said = try_run(&u, &args);
        // Since issue #80 `collect-all` names the lease folder and reads on to the travel file.
        assert!(
            said.contains("cannot read ") && !said.contains("secret-folder"),
            "{said}"
        );
        assert!(
            args[0] != "collect" || said.starts_with("cannot read "),
            "{said}"
        );
    }
    let (out, _) = answers(&u);
    assert!(
        out.contains("leases-x.csv (") && !out.contains("secret-folder"),
        "{out}"
    );
}

// ---- a saved row that no record gives ----

/// What `answers`, `police` and the evidence page must all say about such a row.
fn named_everywhere(u: &Path, days: &str) {
    let (out, code) = answers(u);
    assert!(
        code != 0 && out.contains(&format!("{days} is in your list and in no file read since")),
        "{out}"
    );
    let (police, _) = run(u, &["police"]);
    assert!(police.contains("not final"), "{police}");
    let html = page(u);
    assert!(html.contains("Not final"), "{html}");
}

#[test]
fn a_home_that_restore_brought_back_is_named_until_a_put() {
    let u = user("restore-named");
    let v = read_twice(&u, &[CANADA, SHORT], &[CANADA]);
    // The second read took a home out of the list: it is named before the `restore` too.
    let (out, code) = answers(&u);
    assert!(
        code != 0 && out.contains("not in your list any more") && out.contains("2024-01-10"),
        "{out}"
    );
    run(&u, &["restore", &v]);
    named_everywhere(&u, "2024-01-10 to 2024-02-10");
    put_home(&u);
    let (out, _) = answers(&u);
    assert!(!held(&out, "addresses"), "{out}");
    // The `put` list outlives the next collect.
    another_file(&u);
    let (out, _) = answers(&u);
    assert!(!out.contains("in no file read since"), "{out}");
}

#[test]
fn a_job_that_restore_brought_back_is_named() {
    let u = user("restore-named-job");
    let two = format!("{JOBS}Sample Ltd,Developer,,Jan 2015,Dec 2018\n");
    collect(&u, "linkedin", &[("Positions.csv", &two)]);
    let v = kept_before(&u, || {
        let one = format!("{JOBS}Third Inc,Developer,,Jan 2010,Dec 2011\n");
        collect(&u, "linkedin", &[("Positions.csv", &one)]);
    });
    run(&u, &["restore", &v]);
    let (out, code) = answers(&u);
    assert!(
        code != 0
            && out.contains("2015-01-01 to 2018-12-31 is in your list and in no file read since"),
        "{out}"
    );
}

#[test]
fn restore_says_which_rows_only_the_list_has_and_what_keeps_them() {
    let u = user("restore-says");
    let v = read_twice(&u, &[CANADA, SHORT], &[CANADA]);
    let (said, _) = run(&u, &["restore", &v]);
    for words in [
        "addresses: 2024-01-10 to 2024-02-10 is in your list and in no file read since",
        "add the row back to its file and `collect leases` that same file",
        "`put` addresses",
    ] {
        assert!(said.contains(words), "{words}: {said}");
    }
    assert!(!said.contains("Sample Avenue"), "{said}");
    // A restore that brings back no such row says nothing about rows.
    let u = user("restore-says-nothing");
    let v = read_twice(&u, &[CANADA], &[CANADA, OLD_HOME]);
    let (said, _) = run(&u, &["restore", &v]);
    assert!(!said.contains("in no file read since"), "{said}");
}

// ---- a collect that removes a row says so ----

/// The one line of `collect` output about removed rows. Days only.
fn removed_line(said: &str) -> Option<&str> {
    said.lines().find(|l| {
        l.contains(": these rows are not in your list any more: ") && !l.starts_with("FAIL")
    })
}

#[test]
fn a_collect_names_the_days_of_each_row_it_removes() {
    // One name, written again with fewer rows.
    let u = user("removes-rows");
    let both = leases(&[CANADA, SHORT, OLD_HOME]);
    let said = collect(&u, "leases", &[("leases.csv", &both)]);
    assert_eq!(removed_line(&said), None, "{said}");
    let said = collect(&u, "leases", &[("leases.csv", &leases(&[CANADA]))]);
    assert_eq!(
        removed_line(&said),
        Some(
            "leases: these rows are not in your list any more: 2024-01-10 to 2024-02-10; 2015-01-01 to 2015-06-30"
        ),
        "{said}"
    );
    // Another file removes the row that `restore` brought back.
    let u = user("removes-restored");
    let v = read_twice(&u, &[CANADA, SHORT], &[CANADA]);
    run(&u, &["restore", &v]);
    let said = collect(&u, "leases", &[("old-homes.csv", &leases(&[OLD_HOME]))]);
    let line = removed_line(&said).unwrap_or_else(|| panic!("{said}"));
    assert!(line.ends_with(": 2024-01-10 to 2024-02-10"), "{line}");
    // LinkedIn: the employer stays out of the line.
    let u = user("removes-job");
    let two = format!("{JOBS}Sample Ltd,Developer,,Jan 2015,Dec 2018\n");
    collect(&u, "linkedin", &[("Positions.csv", &two)]);
    let said = collect(&u, "linkedin", &[("Positions.csv", JOBS)]);
    let line = removed_line(&said).unwrap_or_else(|| panic!("{said}"));
    assert!(
        line.ends_with(": 2015-01-01 to 2018-12-31") && !line.contains("Sample"),
        "{line}"
    );
}

#[test]
fn a_collect_that_removes_no_row_says_nothing_about_removing() {
    let u = user("removes-none");
    collect(&u, "leases", &[("leases.csv", &leases(&[CANADA]))]);
    for (name, rows) in [
        ("leases.csv", &[CANADA][..]),
        ("leases.csv", &[CANADA, OLD_HOME]),
        ("more.csv", &[SHORT]),
    ] {
        let said = collect(&u, "leases", &[(name, &leases(rows))]);
        assert_eq!(removed_line(&said), None, "{said}");
    }
    // After a `put` the list is yours: a collect takes nothing out of it.
    put_home(&u);
    let said = collect(&u, "leases", &[("leases.csv", &leases(&[BAD]))]);
    assert_eq!(removed_line(&said), None, "{said}");
}

// ---- restore with no draft to read: the newest kept version holds the record ----

#[derive(Clone, Copy)]
enum Gone {
    Damaged,
    Deleted,
}
const GONE: [(Gone, &str); 2] = [(Gone::Damaged, "damaged"), (Gone::Deleted, "deleted")];

/// v1 is the draft after `a/leases.csv` was read as `first`. v2 is the draft after `next`
/// was read too. Then the current draft is lost. Returns (v1, v2).
fn lost_after_two_reads(
    u: &Path,
    how: Gone,
    first: &[&str],
    next: (&str, &[&str]),
) -> (String, String) {
    ready_but_for_the_lists(u);
    let read = |u: &Path, name: &str, rows: &[&str]| {
        collect_bytes(u, "leases", name, leases(rows).as_bytes());
    };
    read(u, "a/leases.csv", first);
    let jobs = |name: &str, text: &str| {
        collect(u, "linkedin", &[(name, text)]);
    };
    let (v1, v2);
    if next.0 == "a/leases.csv" {
        v1 = kept_before(u, || read(u, next.0, next.1));
    } else {
        // A read that adds no saved row keeps no version: another step keeps v1.
        v1 = kept_before(u, || jobs("Positions.csv", JOBS));
        read(u, next.0, next.1);
    }
    v2 = kept_before(u, || put_job(u));
    match how {
        Gone::Damaged => std::fs::write(D::answers_file(u), "damaged").unwrap(),
        Gone::Deleted => std::fs::remove_file(D::answers_file(u)).unwrap(),
    }
    (v1, v2)
}
/// `restore`, which must say that every file is to be collected again.
fn restore_after_loss(u: &Path, version: &str) {
    let (said, _) = run(u, &["restore", version]);
    for words in [
        "collect nomads",
        "`collect leases` and `collect linkedin` with every file again",
    ] {
        assert!(said.contains(words), "{words}: {said}");
    }
}
/// The bad row of `b/abroad.csv` is named, and nothing is final.
fn open_row_is_named(u: &Path) {
    let (out, code) = answers(u);
    assert!(
        code != 0 && out.contains("abroad.csv row 2 (no end date it can read)"),
        "{out}"
    );
    let (police, _) = run(u, &["police"]);
    assert!(police.contains("not final"), "{police}");
}

#[test]
fn an_unread_row_stays_named_after_two_restores_over_a_lost_draft() {
    for (how, tag) in GONE {
        let u = user(&format!("gone-a-{tag}"));
        let (v1, v2) = lost_after_two_reads(&u, how, &[CANADA], ("b/abroad.csv", &[BAD]));
        restore_after_loss(&u, &v1);
        run(&u, &["restore", &v2]);
        open_row_is_named(&u);
    }
}

#[test]
fn a_home_stays_after_two_restores_over_a_lost_draft_and_a_collect() {
    for (how, tag) in GONE {
        let u = user(&format!("gone-b-{tag}"));
        let (v1, v2) = lost_after_two_reads(&u, how, &[CANADA], ("b/abroad.csv", &[LONG]));
        restore_after_loss(&u, &v1);
        run(&u, &["restore", &v2]);
        collect_bytes(&u, "leases", "a/old.csv", leases(&[OLD_HOME]).as_bytes());
        assert_eq!(sample_ends(&u), ["2024-03-20"], "{tag}");
    }
}

#[test]
fn a_fixed_date_stays_fixed_after_two_restores_over_a_lost_draft() {
    for (how, tag) in GONE {
        let u = user(&format!("gone-c-{tag}"));
        let fixed: (&str, &[&str]) = ("a/leases.csv", &[CANADA, LONG]);
        let (v1, v2) = lost_after_two_reads(&u, how, &[CANADA, SHORT], fixed);
        restore_after_loss(&u, &v1);
        run(&u, &["restore", &v2]);
        collect_bytes(&u, "leases", "a/old.csv", leases(&[OLD_HOME]).as_bytes());
        assert_eq!(sample_ends(&u), ["2024-03-20"], "{tag}");
    }
}

#[test]
fn an_unread_row_is_named_after_one_restore_over_a_lost_draft() {
    for (how, tag) in GONE {
        let u = user(&format!("gone-e-{tag}"));
        let (v1, _) = lost_after_two_reads(&u, how, &[CANADA], ("b/abroad.csv", &[BAD]));
        restore_after_loss(&u, &v1);
        open_row_is_named(&u);
    }
}

// ---- small rules of `restore` and `put` ----

/// The record inside a readable draft is damaged: its note stays, and its files are gone.
fn damage_the_record(u: &Path) {
    let file = D::answers_file(u);
    let mut a = D::read_answers(&file).unwrap();
    a.remove("_files");
    D::write_answers(&file, &a).unwrap();
}

#[test]
fn a_restore_over_a_damaged_record_takes_the_restored_one_and_keeps_the_damage() {
    let u = user("restore-over-damage");
    ready_but_for_the_lists(&u);
    collect(&u, "leases", &[("leases.csv", &leases(&[CANADA, BAD]))]);
    let v = kept_before(&u, || put_job(&u));
    damage_the_record(&u);
    run(&u, &["restore", &v]);
    let (out, _) = answers(&u);
    // The record of the restored draft is used.
    assert!(
        out.contains("leases.csv row 3 (no end date it can read)"),
        "{out}"
    );
    // And the damage is still said.
    assert!(out.contains("record of your leases files"), "{out}");
}

#[test]
fn a_second_put_answers_only_what_was_there() {
    let u = user("two-puts");
    ready_but_for_the_lists(&u);
    let both = leases(&[CANADA, SHORT]);
    collect(&u, "leases", &[("leases.csv", &both)]);
    put_home(&u);
    collect(&u, "leases", &[("leases.csv", &leases(&[CANADA]))]);
    put_home(&u);
    // The second `put` did not see this row: the marks of the first one are gone.
    collect(&u, "leases", &[("leases.csv", &both)]);
    let (out, _) = answers(&u);
    assert!(
        held(&out, "addresses") && out.contains("leases.csv row 3"),
        "{out}"
    );
}

#[test]
fn a_put_answers_the_row_of_one_file_not_of_another_with_the_same_text() {
    let u = user("same-text");
    let bad = leases(&[CANADA, BAD]);
    collect_bytes(&u, "leases", "one/leases.csv", bad.as_bytes());
    put_home(&u);
    let (out, _) = answers(&u);
    assert!(!held(&out, "addresses"), "{out}");
    collect_bytes(&u, "leases", "two/leases.csv", bad.as_bytes());
    let (out, _) = answers(&u);
    assert!(
        held(&out, "addresses") && out.contains("leases.csv row 3 (no end date it can read)"),
        "{out}"
    );
}

#[test]
fn a_list_that_main_saved_in_a_restored_draft_stays_named_after_a_collect() {
    let u = user("restore-main-list");
    ready_but_for_the_lists(&u);
    let old = leases(&[CANADA, SHORT]);
    collect_bytes(&u, "leases", "old/leases.csv", old.as_bytes());
    as_main_writes_it(&u);
    // This version is the draft of `main`. The current one gets a record of its own, after
    // a `put`, so it never saw that list.
    let v = kept_before(&u, || put_home(&u));
    let canada = leases(&[CANADA]);
    collect_bytes(&u, "leases", "new/leases.csv", canada.as_bytes());
    run(&u, &["restore", &v]);
    collect_bytes(&u, "leases", "new/leases.csv", canada.as_bytes());
    let (out, _) = answers(&u);
    assert!(
        held(&out, "addresses")
            && out.contains("older version")
            && out.contains("2024-01-10 to 2024-02-10"),
        "{out}"
    );
}

/// A draft that `main` wrote has no record of its files. After a `put` and a `restore` to a
/// version from before the last old collect, only a kept version knows what that read.
#[test]
fn restore_names_what_only_a_kept_version_of_main_knows() {
    let u = user("main-between");
    ready_but_for_the_lists(&u);
    collect(&u, "leases", &[("leases.csv", &leases(&[CANADA]))]);
    // What the next step keeps: the leases, and no job yet.
    let v = kept_before(&u, || {
        collect(&u, "linkedin", &[("Positions.csv", JOBS)]);
    });
    for name in versions(&u) {
        let kept = D::versions_dir(&D::answers_file(&u)).join(name);
        let mut old = D::read_answers(&kept).unwrap();
        old.remove("_files");
        old.remove("_files_for");
        D::write_answers(&kept, &old).unwrap();
    }
    as_main_writes_it(&u);
    put(
        &u,
        "[[activities]]\nfrom = \"1990-01-01\"\nto = \"1990-02-01\"\nwhat = \"own\"\n",
    );
    run(&u, &["restore", &v]);
    let (out, _) = answers(&u);
    assert!(
        held(&out, "activities") && out.contains("older version") && out.contains("2019-01-01"),
        "{out}"
    );
}

/// The kept versions are for a draft that was lost or restored: nothing else reads them.
#[test]
fn collect_and_answers_read_no_kept_version() {
    let u = user("no-version-read");
    ready_but_for_the_lists(&u);
    let both = leases(&[CANADA, SHORT]);
    collect(&u, "leases", &[("leases.csv", &both)]);
    collect(&u, "linkedin", &[("Positions.csv", JOBS)]);
    put_home(&u);
    let v = versions(&u)[0].clone();
    let before = D::version_reads();
    collect(&u, "leases", &[("leases.csv", &both)]);
    collect(&u, "linkedin", &[("Positions.csv", JOBS)]);
    put_job(&u);
    answers(&u);
    assert_eq!(D::version_reads(), before);
    // The count is not blind: a `restore` reads them.
    run(&u, &["restore", &v]);
    assert!(D::version_reads() > before);
}

/// The newest version that knows a file wins: a fixed contact file is not named again.
#[test]
fn a_fixed_contact_file_stays_fixed_after_the_draft_is_lost() {
    let u = user("fixed-contact");
    let mail = "Email Address,Primary\nalex@example.com,Yes\n";
    let read = |bytes: &[u8], jobs: &str| {
        let contact = write_file(&u, "a/Email Addresses.csv", bytes);
        let jobs = write_file(&u, "a/Positions.csv", jobs.as_bytes());
        try_run(&u, &["collect".into(), "linkedin".into(), contact, jobs]);
    };
    read(&utf16(mail), JOBS);
    let broken = kept_before(&u, || read(mail.as_bytes(), JOBS));
    kept_before(&u, || put_job(&u));
    std::fs::remove_file(D::answers_file(&u)).unwrap();
    run(&u, &["restore", &broken]);
    let (out, _) = answers(&u);
    assert!(!out.contains("Email Addresses.csv"), "{out}");
}

#[test]
fn a_damaged_newest_kept_version_does_not_hide_what_the_older_ones_know() {
    let u = user("damaged-newest");
    lost_after_two_reads(
        &u,
        Gone::Deleted,
        &[CANADA, BAD],
        ("b/abroad.csv", &[CANADA]),
    );
    let file = D::answers_file(&u);
    let newest = D::list_versions(&file).pop().unwrap();
    std::fs::write(D::versions_dir(&file).join(&newest), "damaged").unwrap();
    collect(&u, "linkedin", &[("Positions.csv", JOBS)]);
    let (out, code) = answers(&u);
    assert!(
        code != 0 && out.contains("leases.csv row 3 (no end date it can read)"),
        "{out}"
    );
    assert!(held(&out, "addresses") && held(&out, "activities"), "{out}");
}

/// Two removed rows and two unread rows: each one is named.
#[test]
fn every_one_of_several_rows_is_named() {
    let u = user("several-rows");
    ready_but_for_the_lists(&u);
    let other = "2023-01-01,now,4 Other Lane,Town,Freedonia,";
    let all = leases(&[CANADA, LONG, OLD_HOME, BAD, other]);
    collect(&u, "leases", &[("leases.csv", &all)]);
    collect(
        &u,
        "leases",
        &[("leases.csv", &leases(&[CANADA, BAD, other]))],
    );
    let (out, _) = answers(&u);
    for words in [
        "2024-01-10 to 2024-03-20",
        "2015-01-01 to 2015-06-30",
        "row 3",
        "row 4",
    ] {
        assert!(out.contains(words), "{words}: {out}");
    }
}

#[test]
fn a_put_clears_the_removed_rows_of_its_own_list_only() {
    let u = user("put-one-list");
    ready_but_for_the_lists(&u);
    let two_jobs = format!("{JOBS}Sample Inc,Tester,\"Toronto, Canada\",Jan 2016,Dec 2018\n");
    collect(&u, "leases", &[("leases.csv", &leases(&[CANADA, LONG]))]);
    collect(&u, "linkedin", &[("Positions.csv", &two_jobs)]);
    collect(&u, "leases", &[("leases.csv", &leases(&[CANADA]))]);
    collect(&u, "linkedin", &[("Positions.csv", JOBS)]);
    let (out, _) = answers(&u);
    assert!(held(&out, "addresses") && held(&out, "activities"), "{out}");
    put_home(&u);
    let (out, _) = answers(&u);
    assert!(
        !held(&out, "addresses") && held(&out, "activities") && out.contains("2016-01-01"),
        "{out}"
    );
}

#[test]
fn restore_prints_the_open_rows_of_both_lists() {
    let u = user("restore-both");
    ready_but_for_the_lists(&u);
    collect(&u, "leases", &[("leases.csv", &leases(&[CANADA, BAD]))]);
    let bad_job = format!("{JOBS}Sample Inc,Tester,\"Toronto, Canada\",someday,\n");
    collect(&u, "linkedin", &[("Positions.csv", &bad_job)]);
    let v = kept_before(&u, || put_home(&u));
    let (said, _) = run(&u, &["restore", &v]);
    for words in ["\naddresses: ", "\nactivities: "] {
        assert!(said.contains(words), "{words}: {said}");
    }
}

/// The same days at another address are another home, so the first one is a removed row.
#[test]
fn a_home_swapped_for_another_with_the_same_days_blocks() {
    let u = user("same-days");
    ready_but_for_the_lists(&u);
    collect(&u, "leases", &[("leases.csv", &leases(&[CANADA]))]);
    let other = CANADA.replace("1 Example Street", "7 Other Road");
    collect(&u, "leases", &[("leases.csv", &leases(&[&other]))]);
    let (out, _) = answers(&u);
    assert!(
        held(&out, "addresses") && out.contains("not in your list any more"),
        "{out}"
    );
}

// ---- the review of part 1: a row is there only if every day of it is ----

const HERE: &str = "7 Elm Street,Town,Canada,";

fn span(from: &str, to: &str, place: &str) -> String {
    format!("{from},{to},{place}")
}

/// Reads `leases.csv` as `first`, then as `second`, and returns `answers`.
fn saved_again(tag: &str, first: &[&str], second: &[&str]) -> String {
    let u = user(tag);
    ready_but_for_the_lists(&u);
    collect(&u, "leases", &[("leases.csv", &leases(first))]);
    collect(&u, "leases", &[("leases.csv", &leases(second))]);
    answers(&u).0
}

#[test]
fn a_dropped_home_that_shares_a_day_with_its_neighbour_is_named() {
    let a = span("2015-01-01", "2019-01-01", HERE);
    let b = span("2019-01-01", "present", HERE);
    let out = saved_again("neighbour", &[&a, &b], &[&b]);
    assert!(
        held(&out, "addresses") && out.contains("2015-01-01"),
        "{out}"
    );
}

#[test]
fn a_new_row_keeps_every_part_that_the_old_row_had() {
    let a = span("2016-01-01", "2017-01-01", HERE);
    let bare = "2016-01-01,2017-01-01,,Town,Canada,";
    let out = saved_again("street-lost", &[&a], &[bare]);
    assert!(held(&out, "addresses"), "{out}");
    let out = saved_again("street-given", &[bare], &[&a]);
    assert!(!held(&out, "addresses"), "{out}");
    // One row with no street cannot stand for two homes.
    let b = span("2016-01-01", "2017-01-01", "9 Oak Street,Town,Canada,");
    let wide = "2015-01-01,2018-01-01,,Town,Canada,";
    let out = saved_again("two-homes", &[&a, &b], &[wide]);
    assert!(held(&out, "addresses"), "{out}");
    // A job with no company name is the same job only under the same title.
    let u = user("other-title");
    ready_but_for_the_lists(&u);
    jobs(&u, ",Developer,,Jan 2016,Dec 2017\n");
    jobs(&u, ",Tester,,Jan 2016,Dec 2017\n");
    assert!(names_a_job(&u, "2016-01-01"), "{}", answers(&u).0);
}

#[test]
fn a_lease_cut_shorter_blocks_once_and_says_days_are_gone() {
    let long = span("2015-01-01", "2019-01-01", HERE);
    let short = span("2015-01-01", "2018-01-01", HERE);
    let out = saved_again("shorter", &[&long], &[&short]);
    assert!(held(&out, "addresses"), "{out}");
    assert!(out.contains("are not in your list any more"), "{out}");
    let u = env().join("users/shorter");
    let rows = draft(&u)["addresses"].clone();
    put(
        &u,
        &D::to_toml(&A::Answers::from_iter([("addresses".to_string(), rows)])),
    );
    assert!(!held(&answers(&u).0, "addresses"));
}

#[test]
fn a_normal_update_gives_no_new_block() {
    let open = span("2019-01-01", "present", HERE);
    let left = span("2019-01-01", "2024-03-31", HERE);
    let new = "2024-04-01,present,9 Oak Street,Town,Canada,";
    let out = saved_again("move-out", &[&open], &[&left, new]);
    assert!(!held(&out, "addresses"), "{out}");
    let out = saved_again("same-file", &[&open], &[&open]);
    assert!(!held(&out, "addresses"), "{out}");
    let older = span("2015-01-01", "2018-12-31", "3 Old Road,Town,Canada,");
    let out = saved_again("one-more", &[&open], &[&older, &open]);
    assert!(!held(&out, "addresses"), "{out}");
}

#[test]
fn two_rows_do_not_cover_one_row_together() {
    let one = span("2015-01-01", "2019-01-01", HERE);
    let a = span("2015-01-01", "2016-12-31", HERE);
    let b = span("2017-01-01", "2019-01-01", HERE);
    let out = saved_again("split", &[&one], &[&a, &b]);
    assert!(held(&out, "addresses"), "{out}");
}

/// Reads `Positions.csv` as the usual job and `rows`.
fn jobs(u: &Path, rows: &str) {
    let text = format!("{JOBS}{rows}");
    collect(u, "linkedin", &[("Positions.csv", &text)]);
}
fn names_a_job(u: &Path, from: &str) -> bool {
    let out = answers(u).0;
    let gone = |l: &str| l.starts_with("FAIL activities: these rows are not") && l.contains(from);
    out.lines().any(gone)
}
fn names_a_home(u: &Path, from: &str) -> bool {
    let out = answers(u).0;
    let gone = |l: &str| l.starts_with("FAIL addresses: these rows are not") && l.contains(from);
    out.lines().any(gone)
}
/// `put` of one list, one more step so that a version keeps it, then the draft is lost.
fn lost_after_put(u: &Path, list: &str) {
    put(u, list);
    put(u, "representative = false\n");
    lose(u);
}
fn says_removed(u: &Path) -> bool {
    answers(u).0.contains("not in your list any more")
}
/// `Positions.csv` with `rows` only: no other job can cover their days.
fn alone(u: &Path, rows: &str) {
    let header = JOBS.lines().next().unwrap();
    collect(
        u,
        "linkedin",
        &[("Positions.csv", &format!("{header}\n{rows}"))],
    );
}
/// `put` of one list with rows that have no `to` at all, or an empty one.
fn put_open(u: &Path, list: &str, fields: &str, to: &str) {
    put(
        u,
        &format!("[[{list}]]\nfrom = \"2016-01-01\"\n{to}{fields}\n"),
    );
}
const HOME_ROW: &str = "address = \"7 Elm Street\"\ncity = \"Town\"\ncountry = \"Canada\"";
const JOB_ROW: &str = "what = \"work: Developer\"\norganization = \"Sample Inc\"";

#[test]
fn a_row_with_no_end_day_that_did_not_change_is_never_named() {
    for (tag, to) in [("no-to", ""), ("empty-to", "to = \"\"\n")] {
        let u = user(tag);
        put_open(&u, "addresses", HOME_ROW, to);
        jobs(&u, "");
        assert!(!says_removed(&u), "{}", answers(&u).0);
        put_open(&u, "activities", JOB_ROW, to);
        collect(&u, "leases", &[("leases.csv", &leases(&[CANADA]))]);
        assert!(!says_removed(&u), "{}", answers(&u).0);
    }
}

#[test]
fn a_row_that_was_there_does_not_stand_for_a_dropped_current_one() {
    let u = user("current-dropped");
    ready_but_for_the_lists(&u);
    let short = "Sample Inc,Tester,,Jan 2016,Mar 2016\nOther Corp,Developer,,Jan 2017,\n";
    jobs(&u, &format!("Sample Inc,Sample,,Jan 2016,\n{short}"));
    jobs(&u, short);
    assert!(
        names_a_job(&u, "2016-01-01 to present"),
        "{}",
        answers(&u).0
    );
    let open = span("2016-01-01", "present", HERE);
    let done = span("2016-01-01", "2016-03-31", HERE);
    let out = saved_again("current-home", &[&open, &done], &[&done]);
    assert!(held(&out, "addresses"), "{out}");
}

#[test]
fn a_row_with_a_blank_part_blocks_only_when_it_is_gone() {
    let u = user("no-company");
    ready_but_for_the_lists(&u);
    alone(&u, ",Developer,\"Toronto, Canada\",Jan 2020,\n");
    alone(
        &u,
        ",Developer,\"Toronto, Canada\",Jan 2020,Mar 2024\nOther Corp,Tester,\"Toronto, Canada\",Apr 2024,\n",
    );
    assert!(!says_removed(&u), "{}", answers(&u).0);
    let u = user("no-company-longer");
    ready_but_for_the_lists(&u);
    jobs(&u, ",Developer,\"Toronto, Canada\",Mar 2020,Jun 2020\n");
    jobs(&u, ",Developer,\"Toronto, Canada\",Jan 2020,Aug 2020\n");
    assert!(!says_removed(&u), "{}", answers(&u).0);
    let short = "2016-01-01,2016-06-30,7 Elm Street,,Canada,";
    let long = "2016-01-01,2016-12-31,7 Elm Street,,Canada,";
    let out = saved_again("no-city", &[short], &[long]);
    assert!(!out.contains("not in your list any more"), "{out}");
}

#[test]
fn a_blank_part_does_not_let_an_older_row_hide_a_removed_one() {
    let u = user("bare-job");
    ready_but_for_the_lists(&u);
    let other = "Other Corp,Developer,,Jan 2015,Dec 2018\n";
    jobs(&u, &format!(",Developer,,Jan 2016,Dec 2017\n{other}"));
    jobs(&u, other);
    assert!(names_a_job(&u, "2016-01-01"), "{}", answers(&u).0);
    let bare = "2019-06-01,2020-01-01,,Toronto,Canada,";
    let out = saved_again("bare-home", &[bare, CANADA], &[CANADA]);
    assert!(held(&out, "addresses"), "{out}");
}

#[test]
fn a_named_row_clears_when_it_is_back_or_a_new_row_stands_for_it() {
    let wide = "2015-01-01,2015-07-31,3 Old Road,Town,Canada,";
    for (tag, later) in [("back", OLD_HOME), ("longer", wide)] {
        let u = one_of_two_dropped(tag);
        assert!(names_the_old_home(&u), "{}", answers(&u).0);
        collect(&u, "leases", &[("leases.csv", &leases(&[CANADA, later]))]);
        assert!(!says_removed(&u), "{}", answers(&u).0);
    }
    // After a loss the first list starts empty, so each of its rows is new.
    let u = one_of_two_dropped("longer-after-loss");
    lose(&u);
    collect(&u, "leases", &[("leases.csv", &leases(&[CANADA, wide]))]);
    assert!(!says_removed(&u), "{}", answers(&u).0);
}

#[test]
fn an_end_given_to_a_row_with_no_end_day_at_all_is_not_a_removal() {
    let u = user("end-given");
    ready_but_for_the_lists(&u);
    let home = format!("[[addresses]]\nfrom = \"2016-01-01\"\n{HOME_ROW}\n");
    lost_after_put(&u, &home);
    let home = span("2016-01-01", "2020-01-01", HERE);
    collect(&u, "leases", &[("leases.csv", &leases(&[&home]))]);
    assert!(!names_a_home(&u, "2016-01-01"), "{}", answers(&u).0);
}

#[test]
fn a_dropped_job_that_shares_a_month_with_another_role_is_named() {
    let u = user("two-roles");
    ready_but_for_the_lists(&u);
    let later = "Sample Inc,Lead,\"Toronto, Canada\",Dec 2018,Dec 2020\n";
    let both = format!("{JOBS}{later}Sample Inc,Tester,\"Toronto, Canada\",Jan 2016,Dec 2018\n");
    collect(&u, "linkedin", &[("Positions.csv", &both)]);
    collect(
        &u,
        "linkedin",
        &[("Positions.csv", &format!("{JOBS}{later}"))],
    );
    let (out, _) = answers(&u);
    assert!(
        held(&out, "activities") && out.contains("2016-01-01"),
        "{out}"
    );
}

fn damage_versions(u: &Path) {
    let file = D::answers_file(u);
    for v in versions(u) {
        std::fs::write(D::versions_dir(&file).join(v), "damaged").unwrap();
    }
}

#[test]
fn a_lost_draft_with_no_readable_version_is_not_read_until_a_put() {
    let u = user("no-version");
    ready_but_for_the_lists(&u);
    collect(&u, "leases", &[("leases.csv", &leases(&[CANADA, BAD]))]);
    damage_versions(&u);
    lose(&u);
    collect(&u, "leases", &[("leases.csv", &leases(&[CANADA]))]);
    let (out, _) = answers(&u);
    assert!(out.contains("with every file again"), "{out}");
    assert!(out.contains("`collect linkedin`"), "{out}");
    put_lists(&u);
    let (out, _) = answers(&u);
    assert!(!out.contains("FAIL addresses"), "{out}");
}

/// Two homes, then one: the dropped one is in a kept version.
fn one_of_two_dropped(tag: &str) -> PathBuf {
    let u = user(tag);
    ready_but_for_the_lists(&u);
    let two = leases(&[CANADA, OLD_HOME]);
    collect(&u, "leases", &[("leases.csv", &two)]);
    collect(&u, "leases", &[("leases.csv", &leases(&[CANADA]))]);
    u
}
fn lose(u: &Path) {
    std::fs::remove_file(D::answers_file(u)).unwrap();
}
fn put_lists(u: &Path) {
    let d = draft(u);
    for list in ["addresses", "activities"] {
        if let Some(rows) = d.get(list) {
            let one = A::Answers::from_iter([(list.to_string(), rows.clone())]);
            put(u, &D::to_toml(&one));
        }
    }
}
fn names_the_old_home(u: &Path) -> bool {
    answers(u).0.contains("2015-01-01 to 2015-06-30")
}

#[test]
fn a_home_dropped_just_before_the_loss_is_named() {
    let u = user("drop-then-lose");
    ready_but_for_the_lists(&u);
    collect(
        &u,
        "leases",
        &[("leases.csv", &leases(&[CANADA, OLD_HOME]))],
    );
    collect(&u, "leases", &[("leases.csv", &leases(&[CANADA]))]);
    lose(&u);
    collect(&u, "leases", &[("leases.csv", &leases(&[CANADA]))]);
    assert!(names_the_old_home(&u), "{}", answers(&u).0);
}

#[test]
fn a_home_that_a_kept_put_removed_does_not_come_back_after_a_loss() {
    let u = user("put-removed");
    ready_but_for_the_lists(&u);
    collect(
        &u,
        "leases",
        &[("leases.csv", &leases(&[CANADA, OLD_HOME]))],
    );
    let rows = draft(&u)["addresses"].as_array().unwrap().clone();
    let keep: Vec<&Value> = rows
        .iter()
        .filter(|r| r["from"] != json!("2015-01-01"))
        .collect();
    put(
        &u,
        &D::to_toml(&A::Answers::from_iter([(
            "addresses".to_string(),
            json!(keep),
        )])),
    );
    put_job(&u);
    lose(&u);
    put_job(&u);
    let (out, _) = answers(&u);
    let gone =
        |l: &str| l.starts_with("FAIL addresses: these rows are not") && l.contains("2015-01-01");
    assert!(!out.lines().any(gone), "{out}");
}

#[test]
fn a_gone_home_is_named_after_two_puts_a_loss_and_a_restore() {
    let u = one_of_two_dropped("puts-then-lose");
    put_lists(&u);
    put_lists(&u);
    lose(&u);
    let newest = versions(&u).pop().unwrap();
    run(&u, &["restore", &newest]);
    assert!(names_the_old_home(&u), "{}", answers(&u).0);
}

#[test]
fn a_home_that_only_an_old_version_of_an_older_build_knows_is_named() {
    let u = user("older-build");
    ready_but_for_the_lists(&u);
    collect(
        &u,
        "leases",
        &[("leases.csv", &leases(&[CANADA, OLD_HOME]))],
    );
    put_job(&u);
    collect(&u, "leases", &[("leases.csv", &leases(&[CANADA]))]);
    // The older build kept no note of removed rows.
    let file = D::answers_file(&u);
    let mut a = D::read_answers(&file).unwrap();
    a.get_mut("_files")
        .unwrap()
        .as_object_mut()
        .unwrap()
        .remove("gone");
    D::write_answers(&file, &a).unwrap();
    for _ in 0..3 {
        put_job(&u);
    }
    lose(&u);
    collect(&u, "leases", &[("leases.csv", &leases(&[CANADA]))]);
    assert!(names_the_old_home(&u), "{}", answers(&u).0);
}

#[test]
fn a_home_gone_again_after_a_put_is_named_again() {
    let u = user("gone-again");
    ready_but_for_the_lists(&u);
    let two = leases(&[CANADA, OLD_HOME]);
    collect(&u, "leases", &[("leases.csv", &two)]);
    let both = kept_before(&u, || {
        collect(&u, "leases", &[("leases.csv", &leases(&[CANADA]))]);
    });
    put_lists(&u);
    assert!(!names_the_old_home(&u), "{}", answers(&u).0);
    run(&u, &["restore", &both]);
    collect(&u, "leases", &[("leases.csv", &leases(&[CANADA]))]);
    assert!(names_the_old_home(&u), "{}", answers(&u).0);
}

#[test]
fn a_put_version_restored_after_a_home_went_again_does_not_answer_it() {
    let u = one_of_two_dropped("put-undone");
    let before_put = kept_before(&u, || put_lists(&u));
    let with_put = kept_before(&u, || put_job(&u));
    run(&u, &["restore", &before_put]);
    collect(
        &u,
        "leases",
        &[("leases.csv", &leases(&[CANADA, OLD_HOME]))],
    );
    collect(&u, "leases", &[("leases.csv", &leases(&[CANADA]))]);
    run(&u, &["restore", &with_put]);
    assert!(names_the_old_home(&u), "{}", answers(&u).0);
}

#[test]
fn restore_to_before_a_kept_put_names_the_home_it_removed_after_a_loss() {
    let u = one_of_two_dropped("answered-then-lost");
    let before_put = kept_before(&u, || put_lists(&u));
    put_job(&u);
    lose(&u);
    put_job(&u);
    assert!(!names_the_old_home(&u), "{}", answers(&u).0);
    run(&u, &["restore", &before_put]);
    assert!(names_the_old_home(&u), "{}", answers(&u).0);
}

// ---- the third review: one test for each part of the rule ----

const SCHOOLS: &str = "School Name,Start Date,End Date,Notes,Degree Name,Activities\nExample University,2010,2012,,BSc,\n";

#[test]
fn a_job_does_not_stand_for_study_at_the_same_place() {
    let u = user("study-stays-study");
    ready_but_for_the_lists(&u);
    let both = format!("{SCHOOLS}Sample Inc,2016,2017,,BSc,\n");
    collect(&u, "linkedin", &[("Education.csv", &both)]);
    let job = format!("{JOBS}Sample Inc,Developer,,Jan 2015,\n");
    let files = [("Education.csv", SCHOOLS), ("Positions.csv", job.as_str())];
    collect(&u, "linkedin", &files);
    assert!(names_a_job(&u, "2016-"), "{}", answers(&u).0);
}

#[test]
fn a_job_at_another_company_does_not_stand_in() {
    let u = user("other-company");
    ready_but_for_the_lists(&u);
    jobs(&u, "Sample Inc,Developer,,Jan 2016,Dec 2017\n");
    jobs(&u, "Other Corp,Developer,,Jan 2016,Dec 2017\n");
    assert!(names_a_job(&u, "2016-01-01"), "{}", answers(&u).0);
}

#[test]
fn the_same_street_in_another_city_or_country_does_not_stand_in() {
    let home = span("2016-01-01", "2017-01-01", HERE);
    for (tag, place) in [
        ("other-city", "7 Elm Street,Village,Canada,"),
        ("other-country", "7 Elm Street,Town,France,"),
    ] {
        let out = saved_again(tag, &[&home], &[&span("2016-01-01", "2017-01-01", place)]);
        let gone = "these rows are not in your list any more: 2016-01-01 to 2017-01-01";
        assert!(out.contains(gone), "{out}");
    }
}

#[test]
fn a_day_that_cannot_be_read_needs_the_same_first_or_last_day() {
    let cases = [
        ("same-first", "2016-01-01", "summer", false),
        ("same-last", "spring", "2017-12-31", false),
        ("neither", "spring", "summer", true),
    ];
    for (tag, from, to, named) in cases {
        let u = user(tag);
        ready_but_for_the_lists(&u);
        let row = format!("[[activities]]\nfrom = \"{from}\"\nto = \"{to}\"\n{JOB_ROW}\n");
        lost_after_put(&u, &row);
        jobs(&u, "Sample Inc,Developer,,Jan 2016,Dec 2017\n");
        assert_eq!(names_a_job(&u, from), named, "{tag}: {}", answers(&u).0);
    }
}

#[test]
fn a_blank_end_counts_as_no_end() {
    for (tag, to) in [("blank-gone", ""), ("blank-empty", "to = \"\"\n")] {
        let u = user(tag);
        ready_but_for_the_lists(&u);
        let row = format!("[[addresses]]\nfrom = \"2016-01-01\"\n{to}{HOME_ROW}\n");
        lost_after_put(&u, &row);
        // The same home from an earlier day, still with no end.
        let earlier = span("2015-01-01", "present", HERE);
        collect(&u, "leases", &[("leases.csv", &leases(&[&earlier]))]);
        assert!(!names_a_home(&u, "2016-01-01"), "{tag}: {}", answers(&u).0);
    }
}

#[test]
fn a_kept_note_of_a_removed_row_is_named_when_no_version_holds_the_row() {
    let u = one_of_two_dropped("note-only");
    put_job(&u);
    put_job(&u);
    let file = D::answers_file(&u);
    for name in versions(&u) {
        let path = D::versions_dir(&file).join(name);
        let holds = D::read_answers(&path).is_ok_and(|a| {
            let rows = a.get("addresses").and_then(Value::as_array);
            rows.is_some_and(|r| r.iter().any(|x| x["from"] == json!("2015-01-01")))
        });
        if holds {
            std::fs::write(path, "damaged").unwrap();
        }
    }
    lose(&u);
    collect(&u, "leases", &[("leases.csv", &leases(&[CANADA]))]);
    assert!(names_the_old_home(&u), "{}", answers(&u).0);
}

#[test]
fn a_list_that_a_kept_version_of_main_saved_is_named_after_a_loss() {
    let u = user("main-then-lose");
    ready_but_for_the_lists(&u);
    let two = leases(&[CANADA, OLD_HOME]);
    collect(&u, "leases", &[("leases.csv", &two)]);
    as_main_writes_it(&u);
    put_job(&u);
    lose(&u);
    collect(&u, "leases", &[("leases.csv", &leases(&[CANADA]))]);
    let (out, _) = answers(&u);
    let older = |l: &str| {
        l.starts_with("FAIL addresses") && l.contains("older version") && l.contains("2015-01-01")
    };
    assert!(out.lines().any(older), "{out}");
}

#[test]
fn a_row_that_restore_brought_back_is_not_called_removed() {
    let u = user("back-by-restore");
    ready_but_for_the_lists(&u);
    let two = leases(&[CANADA, OLD_HOME]);
    collect(&u, "leases", &[("leases.csv", &two)]);
    let both = kept_before(&u, || {
        collect(&u, "leases", &[("leases.csv", &leases(&[CANADA]))]);
    });
    assert!(says_removed(&u), "{}", answers(&u).0);
    run(&u, &["restore", &both]);
    assert!(!says_removed(&u), "{}", answers(&u).0);
}

// ---- one row, two spellings (issue #80, parts A, B and C) ----

const HOME_HEAD: &str = "from,to,address,city,country,postal_code\n";
const OLD_DAYS: &str = "2019-01-01,2020-06-30";

/// Two lease files of one home each, read in one collect: the saved list and `answers`.
fn two_leases(tag: &str, a: &str, b: &str) -> (usize, String) {
    let u = user(tag);
    let (a, b) = (format!("{HOME_HEAD}{a}\n"), format!("{HOME_HEAD}{b}\n"));
    collect(&u, "leases", &[("leases-a.csv", &a), ("leases-b.csv", &b)]);
    let saved = draft(&u)["addresses"].as_array().unwrap().len();
    (saved, answers(&u).0)
}

#[test]
fn a_column_under_another_spelling_is_named() {
    let lease = |head: &str| format!("from,to,address,city,country,{head}\n");
    for head in [
        "Postal Code",
        "Postal_Code",
        "POSTAL_CODE",
        "zip",
        "postcode",
        "Town",
    ] {
        let u = user("look-alike");
        let text = format!(
            "from,to,address,country,{head}\n{OLD_DAYS},9 Sample Avenue,Freedonia,A1A 1A1\n"
        );
        let said = collect(&u, "leases", &[("leases.csv", &text)]);
        assert_eq!(named(&said, "leases.csv"), [2], "{head}: {said}");
        assert!(said.contains(head), "{said}");
    }
    for (head, name, row) in [
        ("Company", "Positions.csv", "Example,Jan 2019,"),
        ("Position", "Positions.csv", "Developer,Jan 2019,"),
    ] {
        let u = user("look-alike-job");
        let text = format!("{head},Started On,Finished On\n{row}\n");
        let said = collect(&u, "linkedin", &[(name, &text)]);
        assert!(
            said.contains(head) && said.contains("is not read"),
            "{said}"
        );
    }
    let u = user("look-alike-school");
    let text = "School,Start Date,End Date\nExample University,2012,2016\n";
    let said = collect(&u, "linkedin", &[("Education.csv", text)]);
    assert!(said.contains("\"School\" is not read"), "{said}");
    // A column of its own, an empty one, and a second one beside the read one stay silent.
    for (tag, head, cells) in [
        ("notes", "notes", "kept"),
        ("empty-zip", "zip", ""),
        ("both", "postal_code,zip", "A1A 1A1,A1A 1A1"),
    ] {
        let u = user(tag);
        let text = lease(head) + &format!("{OLD_DAYS},9 Sample Avenue,Town,Freedonia,{cells}\n");
        let said = collect(&u, "leases", &[("leases.csv", &text)]);
        assert!(named(&said, "leases.csv").is_empty(), "{tag}: {said}");
    }
}

#[test]
fn a_comma_without_quotes_is_named_not_saved() {
    // The unit's comma moves each cell one to the right; the empty last cell hides it.
    let moved = format!("{HOME_HEAD}{OLD_DAYS},9 Sample, Apt 3,Town,Freedonia,\n");
    let digit = format!("{HOME_HEAD}{OLD_DAYS},Sample Court, Block, 3,\n");
    for (tag, text) in [("postal", moved), ("country", digit)] {
        let u = user(tag);
        let said = collect(&u, "leases", &[("leases.csv", &text)]);
        assert_eq!(named(&said, "leases.csv"), [2], "{tag}: {said}");
        assert!(said.contains("quotes"), "{said}");
        assert!(draft(&u).get("addresses").is_none(), "{tag}");
    }
    for code in ["", "N/A", "none", "A1A 1A1", "75001", "SW1A 1AA"] {
        let u = user("quoted");
        let text = format!("{HOME_HEAD}{OLD_DAYS},\"9 Sample, Apt 3\",Town,Freedonia,{code}\n");
        let said = collect(&u, "leases", &[("leases.csv", &text)]);
        assert!(named(&said, "leases.csv").is_empty(), "{code}: {said}");
    }
}

#[test]
fn a_year_far_ahead_is_named() {
    for (tag, from, to) in [
        ("start", "2119-01-01", "present"),
        ("end", "2019-01-01", "2119-01-01"),
    ] {
        let u = user(tag);
        let text = format!("{HOME_HEAD}{from},{to},9 Sample Avenue,Town,Freedonia,\n");
        let said = collect(&u, "leases", &[("leases.csv", &text)]);
        assert_eq!(named(&said, "leases.csv"), [2], "{tag}: {said}");
    }
    let u = user("job-year");
    let text = "Title,Started On,Finished On\nDev,Jan 2119,\n";
    let said = collect(&u, "linkedin", &[("Positions.csv", text)]);
    assert_eq!(named(&said, "Positions.csv"), [2], "{said}");
    let u = user("last-year");
    let text = format!("{HOME_HEAD}2019-01-01,2100-12-31,9 Sample Avenue,Town,Freedonia,\n");
    let said = collect(&u, "leases", &[("leases.csv", &text)]);
    assert!(named(&said, "leases.csv").is_empty(), "{said}");
}

#[test]
fn one_home_written_two_ways_is_one_home() {
    let row = |address: &str, country: &str, code: &str| {
        format!("{OLD_DAYS},\"{address}\",Town,{country},{code}")
    };
    let base = row("12 Sample St", "Freedonia", "A1A 1A1");
    for (tag, other) in [
        ("street", row("12 Sample Street", "Freedonia", "A1A 1A1")),
        ("dot", row("12 sample st.", "Freedonia", "a1a1a1")),
        ("no-code", row("12 Sample St", "Freedonia", "")),
    ] {
        let (saved, out) = two_leases(tag, &base, &other);
        assert_eq!(saved, 1, "{tag}: {out}");
        assert!(!out.contains("do not agree"), "{tag}: {out}");
    }
    for (tag, a, b) in [
        (
            "west",
            "5 Sample St W, Apt 2",
            "5 Sample Street W Apartment 2",
        ),
        ("number", "5 Sample Ave #3", "5 Sample Avenue #3"),
        ("nw", "5 Sample St NW", "5 Sample Street NW"),
        ("ne", "5 Sample St NE", "5 Sample Street NE"),
        ("sw", "5 Sample St SW", "5 Sample Street SW"),
        ("se", "5 Sample St SE", "5 Sample Street SE"),
        ("suite", "5 Sample St Suite 4", "5 Sample Street Suite 4"),
    ] {
        let (saved, out) = two_leases(tag, &row(a, "CA", ""), &row(b, "Canada", ""));
        assert_eq!(saved, 1, "{tag}: {out}");
    }
    // The near misses stay two homes: nothing is merged on a doubt.
    for (tag, a, b) in [
        ("unit", "12 Sample St Apt 3", "12 Sample St Apt 4"),
        (
            "unit-street",
            "12 Sample St Apt 3",
            "12 Sample Street Apt 4",
        ),
        ("one-unit", "12 Sample St", "12 Sample St Apt 3"),
        ("clair", "12 St Clair", "12 Street Clair"),
        ("john", "12 St. John Road", "12 Street John Road"),
        ("first", "12 St N", "12 Street N"),
        ("clair-ave", "12 St Clair Ave", "12 Street Clair Ave"),
        ("range", "5-12 Sample St", "6-12 Sample Street"),
    ] {
        let u = [a, b].map(|x| row(x, "Freedonia", ""));
        let (saved, out) = two_leases(tag, &u[0], &u[1]);
        assert_eq!(saved, 2, "{tag}: {out}");
    }
    let elsewhere = base.replace(",Town,", ",Village,");
    let (saved, out) = two_leases("two-cities", &base, &elsewhere);
    assert_eq!(saved, 2, "{out}");
    let (saved, out) = two_leases(
        "two-codes",
        &base,
        &row("12 Sample St", "Freedonia", "B2B 2B2"),
    );
    assert_eq!(saved, 2, "{out}");
    assert!(out.contains("do not agree"), "{out}");
    // The same home with other days is a disagreement, however the street is written.
    let other = "2019-01-01,2021-06-30,12 Sample Street,Town,Freedonia,A1A 1A1";
    let (_, out) = two_leases("apart", &base, other);
    assert!(out.contains("do not agree"), "{out}");
    assert!(
        out.contains("copy the newer file over the old one, then collect it"),
        "{out}"
    );
}

#[test]
fn ca_is_canada_in_the_country_column_only() {
    let u = user("ca");
    ready_but_for_the_lists(&u);
    let home = |country: &str, province: &str| {
        format!(
            "from,to,address,city,province,country\n2023-01-01,2024-12-31,9 Sample Avenue,Town,{province},{country}\n"
        )
    };
    collect(&u, "leases", &[("leases.csv", &home("CA", "Ontario"))]);
    let (out, _) = run(&u, &["police"]);
    assert!(out.starts_with("no police certificate needed"), "{out}");
    let u = user("ca-province");
    ready_but_for_the_lists(&u);
    collect(&u, "leases", &[("leases.csv", &home("Freedonia", "CA"))]);
    let (out, _) = run(&u, &["police"]);
    assert!(out.contains("Freedonia: needed"), "{out}");
    // "CA" in one file and "Canada" in the other are one home.
    let row = |country: &str| format!("{OLD_DAYS},9 Sample Avenue,Town,{country},");
    let (saved, out) = two_leases("ca-twice", &row("CA"), &row("Canada"));
    assert_eq!(saved, 1, "{out}");
}

#[test]
fn two_leases_that_share_the_border_day_agree() {
    let a = "2019-01-01,2020-06-30,12 Sample St,Town,Freedonia,";
    let b = "2020-06-30,2021-06-30,12 Sample St,Town,Freedonia,";
    let (saved, out) = two_leases("border", a, b);
    assert_eq!(saved, 2, "{out}");
    assert!(!out.contains("do not agree"), "{out}");
    let b = "2020-06-29,2021-06-30,12 Sample St,Town,Freedonia,";
    let (_, out) = two_leases("two-days", a, b);
    assert!(out.contains("do not agree"), "{out}");
}

#[test]
fn a_newer_export_that_agrees_with_the_put_list_does_not_block_again() {
    let u = user("agrees");
    let home = |to: &str| format!("{HOME_HEAD}2019-01-01,{to},9 Sample Avenue,Town,Freedonia,\n");
    collect(&u, "leases", &[("leases-old.csv", &home("present"))]);
    put(
        &u,
        "[[addresses]]\nfrom = \"2019-01-01\"\nto = \"2020-06-30\"\naddress = \"9 Sample Avenue\"\ncity = \"Town\"\ncountry = \"Freedonia\"\n",
    );
    collect(&u, "leases", &[("leases-new.csv", &home("2020-06-30"))]);
    let (out, _) = answers(&u);
    assert!(!out.contains("do not agree"), "{out}");
    collect(&u, "leases", &[("leases-newest.csv", &home("2021-06-30"))]);
    let (out, _) = answers(&u);
    assert!(out.contains("do not agree"), "{out}");
}

#[test]
fn collect_all_names_what_it_cannot_read_and_goes_on() {
    let u = user("broken");
    let dir = u.join("all");
    std::fs::create_dir_all(dir.join("leases-a.csv")).unwrap();
    std::fs::create_dir_all(dir.join("passport")).unwrap();
    for name in ["leases-b.csv", "nomads.csv"] {
        std::os::unix::fs::symlink(dir.join("gone"), dir.join(name)).unwrap();
    }
    let lease = format!("{HOME_HEAD}{OLD_DAYS},9 Sample Avenue,Town,Freedonia,\n");
    std::fs::write(dir.join("leases-c.csv"), &lease).unwrap();
    std::fs::write(dir.join("Positions.csv"), JOBS).unwrap();
    let all = ["collect-all".to_string(), dir.to_string_lossy().to_string()];
    let said = try_run(&u, &all);
    for name in ["leases-a.csv", "leases-b.csv", "nomads.csv", "passport"] {
        assert!(said.contains(name), "{name}: {said}");
    }
    let a = draft(&u);
    for list in ["addresses", "activities"] {
        assert_eq!(a[list].as_array().unwrap().len(), 1, "{list}: {said}");
    }
    let (out, _) = answers(&u);
    assert!(
        out.contains("leases-a.csv") && out.contains("leases-b.csv"),
        "{out}"
    );
    // Once it is a file that reads, its row closes.
    std::fs::remove_dir(dir.join("leases-a.csv")).unwrap();
    std::fs::write(dir.join("leases-a.csv"), &lease).unwrap();
    try_run(&u, &all);
    let (out, _) = answers(&u);
    assert!(
        !out.contains("leases-a.csv (") && out.contains("leases-b.csv"),
        "{out}"
    );
}

/// Two lease files with their own column names: what `collect` said, the draft and `answers`.
fn two_files(tag: &str, a: (&str, &str), b: (&str, &str)) -> (String, usize, String) {
    let u = user(tag);
    let text = |(head, row): (&str, &str)| {
        format!("from,to,address,city,country,{head}\n{OLD_DAYS},{row}\n")
    };
    let (a, b) = (text(a), text(b));
    let said = collect(&u, "leases", &[("leases-a.csv", &a), ("leases-b.csv", &b)]);
    let saved = draft(&u)
        .get("addresses")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    (said, saved, answers(&u).0)
}

#[test]
fn what_differs_between_two_homes_keeps_both() {
    const HOME: &str = "12 Sample St,Town,Freedonia";
    let head = "postal_code,province";
    for (tag, a, b) in [
        ("province", "A1A 1A1,ON", ",BC"),
        ("province-no-code", ",ON", ",BC"),
        ("each-has-one", "A1A 1A1,", ",ON"),
    ] {
        let (a, b) = (format!("{HOME},{a}"), format!("{HOME},{b}"));
        for (x, y) in [(&a, &b), (&b, &a)] {
            let (_, saved, out) = two_files(tag, (head, x), (head, y));
            assert_eq!(saved, 2, "{tag}: {out}");
            assert!(out.contains("do not agree"), "{tag}: {out}");
        }
    }
    for (tag, a, b) in [
        ("short", "A1A 1A1,ON", "A1A 1A1,Ontario"),
        ("one-empty", "A1A 1A1,ON", ",ON"),
        ("no-province", "A1A 1A1,ON", ","),
        // The shorter row sorts first here: the fuller one must still be the one kept.
        ("spaced", "A1A 1A1,", "a1a1a1,ON"),
    ] {
        let (a, b) = (format!("{HOME},{a}"), format!("{HOME},{b}"));
        // The row that says more is the one kept, whichever file comes first.
        for (x, y) in [(&a, &b), (&b, &a)] {
            let (_, saved, out) = two_files(tag, (head, x), (head, y));
            assert_eq!(saved, 1, "{tag}: {out}");
            assert!(!out.contains("do not agree"), "{tag}: {out}");
            let a = draft(&env().join("users").join(tag));
            assert!(a["addresses"][0]["postal_code"].is_string(), "{tag}");
            assert!(a["addresses"][0]["province"].is_string(), "{tag}");
        }
    }
    // A list saved without the province still stands for the row that has one.
    let u = user("older-list");
    put(
        &u,
        "[[addresses]]\nfrom = \"2019-01-01\"\nto = \"2020-06-30\"\naddress = \"12 Sample St\"\ncity = \"Town\"\ncountry = \"Freedonia\"\n",
    );
    let text = format!(
        "{}province\n{OLD_DAYS},{HOME},ON\n",
        "from,to,address,city,country,"
    );
    collect(&u, "leases", &[("leases.csv", &text)]);
    let out = answers(&u).0;
    assert!(
        !out.contains("not in your list") && !out.contains("do not agree"),
        "{out}"
    );
}

#[test]
fn a_filled_place_column_is_read_or_named() {
    const ROW: &str = "12 Sample St,Town,Freedonia";
    for (head, cells) in [
        ("unit", "4"),
        ("Apt", "4"),
        ("Apartment", "4"),
        ("Suite", "400"),
        ("Unit Number", "4"),
        ("Address Line 1", "99 Other Rd"),
        ("address_line_2", "Basement"),
        ("Address 2", "Basement"),
        ("postal_code,zip", "A1A 1A1,B2B 2B2"),
        ("postal_code,Postal", "A1A 1A1,C3C 3C3"),
        ("postal_code,postal_code", "A1A 1A1,B2B 2B2"),
        ("postal_code,postal_code", ",B2B 2B2"),
        ("province,State", "ON,BC"),
        ("street", "99 Other Rd"),
        ("Town", "Village"),
    ] {
        let u = user("place");
        let text = format!("from,to,address,city,country,{head}\n{OLD_DAYS},{ROW},{cells}\n");
        let said = collect(&u, "leases", &[("leases.csv", &text)]);
        assert_eq!(named(&said, "leases.csv"), [2], "{head}: {said}");
        let column = head.rsplit(',').next().unwrap();
        assert!(
            said.contains(&format!("\"{column}\" is not read")),
            "{said}"
        );
    }
    // A column of another thing, and a second column that says the same, stay silent.
    for (tag, head, cells) in [
        ("rent", "rent,landlord", "1000,Example Owner"),
        ("same-zip", "postal_code,zip", "A1A 1A1,a1a1a1"),
        ("same-street", "Address Line 1", "12 sample st"),
        ("empty-unit", "unit", ""),
    ] {
        let u = user(tag);
        let text = format!("from,to,address,city,country,{head}\n{OLD_DAYS},{ROW},{cells}\n");
        let said = collect(&u, "leases", &[("leases.csv", &text)]);
        assert!(named(&said, "leases.csv").is_empty(), "{tag}: {said}");
    }
    for (head, row) in [
        ("Company Name,Company", "Example Corp,Other Corp"),
        ("Title,Position", "Developer,Lead"),
        ("Location,City", "\"Toronto, Canada\",Ottawa"),
    ] {
        let u = user("place-job");
        let text = format!("{head},Started On,Finished On\n{row},Jan 2019,\n");
        let said = collect(&u, "linkedin", &[("Positions.csv", &text)]);
        assert_eq!(named(&said, "Positions.csv"), [2], "{head}: {said}");
    }
}

#[test]
fn a_repaired_link_closes_its_row() {
    let lease = format!("{HOME_HEAD}{OLD_DAYS},9 Sample Avenue,Town,Freedonia,\n");
    for (tag, relink) in [("link-target", true), ("link-file", false)] {
        let u = user(tag);
        let dir = u.join("all");
        std::fs::create_dir_all(&dir).unwrap();
        let (link, target) = (dir.join("leases-b.csv"), u.join("elsewhere.txt"));
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let all = ["collect-all".to_string(), dir.to_string_lossy().to_string()];
        try_run(&u, &all);
        let out = answers(&u).0;
        assert!(out.contains("leases-b.csv ("), "{tag}: {out}");
        if relink {
            std::fs::write(&target, &lease).unwrap();
        } else {
            std::fs::remove_file(&link).unwrap();
            std::fs::write(&link, &lease).unwrap();
        }
        try_run(&u, &all);
        let out = answers(&u).0;
        assert!(!out.contains("leases-b.csv ("), "{tag}: {out}");
        assert_eq!(draft(&u)["addresses"].as_array().unwrap().len(), 1, "{tag}");
    }
}

#[test]
fn a_broken_link_does_not_stop_the_good_files_of_its_kind() {
    let u = user("broken-kind");
    let dir = u.join("all");
    std::fs::create_dir_all(&dir).unwrap();
    for name in ["marital-a.txt", "nomads-a.csv"] {
        std::os::unix::fs::symlink(dir.join("gone"), dir.join(name)).unwrap();
    }
    std::fs::write(dir.join("marital-b.txt"), "Certificate of Marriage\n").unwrap();
    std::fs::write(
        dir.join("nomads-b.csv"),
        "start,end,country\n2025-03-01,2025-03-10,France\n",
    )
    .unwrap();
    let today = NaiveDate::parse_from_str(TODAY, "%Y-%m-%d").unwrap();
    let all = ["collect-all".to_string(), dir.to_string_lossy().to_string()];
    let failed = judge::run(&all, &u, today).expect_err("a file that cannot be read fails the run");
    for name in ["marital-a.txt", "nomads-a.csv"] {
        assert!(failed.contains(&format!("cannot read {name}")), "{failed}");
    }
    let a = draft(&u);
    assert_eq!(a["marital_status"], "married", "{failed}");
    assert_eq!(a["trips"].as_array().unwrap().len(), 1, "{failed}");
}

#[test]
fn a_word_for_a_postal_code_says_it_can_be_left_empty() {
    for code in ["TBD", "Unknown"] {
        let u = user("word-code");
        let text = format!("{HOME_HEAD}{OLD_DAYS},9 Sample Avenue,Town,Freedonia,{code}\n");
        let said = collect(&u, "leases", &[("leases.csv", &text)]);
        assert!(said.contains("leave the cell empty"), "{said}");
    }
}

#[test]
fn only_a_move_shares_a_day_without_a_block() {
    let row = |days: &str| format!("{days},12 Sample St,Town,Freedonia,");
    let long = row("2019-01-01,2020-06-30");
    for (tag, day) in [("last-day", "2020-06-30"), ("first-day", "2019-01-01")] {
        let one = row(&format!("{day},{day}"));
        for (a, b) in [(&long, &one), (&one, &long)] {
            let (_, out) = two_leases(tag, a, b);
            assert!(out.contains("do not agree"), "{tag}: {out}");
        }
    }
}

const PLAIN_HOME: &str = "12 Sample St,Town,Freedonia";

/// A lease file with one more column, and one row for each value, all with the same days.
fn one_more(head: &str, values: &[&str]) -> String {
    let rows = values
        .iter()
        .map(|v| format!("{OLD_DAYS},{PLAIN_HOME},{v}\n"));
    format!(
        "from,to,address,city,country,{head}\n{}",
        rows.collect::<String>()
    )
}

#[test]
fn rows_of_one_home_that_differ_in_an_unread_column_do_not_agree() {
    for (tag, x, y) in [
        ("cell-unit", "Unit No", "Unit No"),
        ("cell-joined", "UnitNo", "Unit No"),
        ("cell-floor", "Floor", "Floor"),
        ("cell-wing", "Wing", "Wing"),
        ("cell-rent", "Rent", "Rent"),
    ] {
        let row = |v: &str| format!("{PLAIN_HOME},{v}");
        let (_, _, out) = two_files(tag, (x, &row("4")), (y, &row("5")));
        let named =
            format!("leases-a.csv row 2 and leases-b.csv row 2 (2019-01-01 to 2020-06-30, {x})");
        assert!(
            held(&out, "addresses") && out.contains(&named),
            "{tag}: {out}"
        );
        let (_, saved, out) = two_files(tag, (x, &row("4")), (y, &row("4")));
        assert!(saved == 1 && !held(&out, "addresses"), "{tag}: {out}");
        // Two rows in one file.
        for (values, block) in [(["4", "5"], true), (["4", "4"], false)] {
            let u = user(tag);
            collect(&u, "leases", &[("leases.csv", &one_more(x, &values))]);
            let out = answers(&u).0;
            let named =
                format!("leases.csv row 2 and leases.csv row 3 (2019-01-01 to 2020-06-30, {x})");
            assert_eq!(held(&out, "addresses"), block, "{tag}: {out}");
            assert_eq!(out.contains(&named), block, "{tag}: {out}");
        }
    }
}

#[test]
fn a_put_answers_the_cells_it_saw_and_a_third_value_blocks_again() {
    let u = user("cells-put");
    let file = |name: &str, unit: &str| {
        collect(&u, "leases", &[(name, &one_more("Unit No", &[unit]))]);
        held(&answers(&u).0, "addresses")
    };
    assert!(!file("a.csv", "4"));
    assert!(file("b.csv", "5"));
    put_home(&u);
    assert!(!held(&answers(&u).0, "addresses"), "{}", answers(&u).0);
    assert!(!file("b.csv", "5"), "{}", answers(&u).0);
    assert!(file("c.csv", "6"), "{}", answers(&u).0);
}

#[test]
fn only_the_same_heading_filled_on_both_rows_can_differ() {
    // A renewal has other days, so its rows are not twins.
    let u = user("cells-renewal");
    let head = "from,to,address,city,country,rent,id";
    let a = format!("{head}\n2019-01-01,2019-12-31,{PLAIN_HOME},1000,A1\n");
    let b = format!("{head}\n2020-01-01,2020-12-31,{PLAIN_HOME},1100,B2\n");
    collect(&u, "leases", &[("a.csv", &a), ("b.csv", &b)]);
    let out = answers(&u).0;
    assert!(!held(&out, "addresses"), "{out}");
    for (tag, x, y) in [
        ("cells-one-heading", ("Unit No", "4"), ("Floor", "2")),
        ("cells-empty", ("Unit No", ""), ("Unit No", "5")),
    ] {
        let (x_row, y_row) = (
            format!("{PLAIN_HOME},{}", x.1),
            format!("{PLAIN_HOME},{}", y.1),
        );
        let (_, saved, out) = two_files(tag, (x.0, &x_row), (y.0, &y_row));
        assert!(saved == 1 && !held(&out, "addresses"), "{tag}: {out}");
    }
    // A record saved by an older version has no cells.
    let u = user("cells-older");
    collect(&u, "leases", &[("a.csv", &one_more("Unit No", &["4"]))]);
    let mut a = draft(&u);
    let row = &mut a.get_mut("_files").unwrap()["read"][0]["rows"][0];
    assert!(row.as_object_mut().unwrap().remove("other").is_some());
    D::write_answers(&D::answers_file(&u), &a).unwrap();
    collect(&u, "leases", &[("b.csv", &one_more("Unit No", &["5"]))]);
    let out = answers(&u).0;
    assert!(!held(&out, "addresses"), "{out}");
}

#[test]
fn collect_names_once_per_file_the_filled_columns_it_does_not_read() {
    let u = user("cells-note");
    let head = "Unit No,Rent,Landlord Address,Floor";
    let text = one_more(head, &["4,7777.55,9 Other Rd,", "4,7777.55,9 Other Rd,"]);
    let said = collect(&u, "leases", &[("leases.csv", &text)]);
    let note = "note: not read in leases.csv: Landlord Address, Rent, Unit No. If one holds a \
                part of the home, put it in address, province or postal_code.";
    assert_eq!(said.matches(note).count(), 1, "{said}");
    let kept = serde_json::to_string(&draft(&u)).unwrap().to_lowercase();
    for cell in ["7777.55", "9 other rd"] {
        assert!(!said.to_lowercase().contains(cell), "{said}");
        assert!(!kept.contains(cell), "{kept}");
    }
    let u = user("cells-no-note");
    let said = collect(&u, "leases", &[("leases.csv", &one_more("Floor", &[""]))]);
    assert!(!said.contains("not read in"), "{said}");
}

#[test]
fn a_state_column_is_a_province() {
    let both = |tag: &str, head: &str, x: &str, y: &str| {
        let (a, b) = (format!("{PLAIN_HOME},{x}"), format!("{PLAIN_HOME},{y}"));
        two_files(tag, (head, &a), (head, &b))
    };
    for head in ["state", "State"] {
        let (said, saved, out) = both(head, head, "ON", "BC");
        assert!(saved == 2 && held(&out, "addresses"), "{head}: {said}{out}");
    }
    let (said, saved, out) = both("state-same", "province,state", "ON,Ontario", "ON,");
    assert!(saved == 1 && !held(&out, "addresses"), "{said}{out}");
    // No word is read as a status: a `state` that says one blocks.
    let (said, saved, out) = both("state-status", "state", "active", "ended");
    assert!(saved == 2 && held(&out, "addresses"), "{said}{out}");
    let (said, _, out) = both("state-beside", "province,state", "ON,signed", "ON,signed");
    assert!(said.contains("the column \"state\" is not read"), "{said}");
    assert!(held(&out, "addresses"), "{out}");
}

#[test]
fn a_cell_is_compared_without_case_and_extra_spaces() {
    let row = |v: &str| format!("{PLAIN_HOME},{v}");
    let (_, saved, out) = two_files("cell-case", ("Wing", &row("Ab  c")), ("Wing", &row("ab c")));
    assert!(saved == 1 && !held(&out, "addresses"), "{out}");
}

/// The `put` saw 4 and 5 under `Unit No` at one home. Another home, or another column, did not.
fn put_of_4_and_5(tag: &str) -> std::path::PathBuf {
    let u = user(tag);
    for (name, unit) in [("a.csv", "4"), ("b.csv", "5")] {
        collect(&u, "leases", &[(name, &one_more("Unit No", &[unit]))]);
    }
    put_home(&u);
    assert!(!held(&answers(&u).0, "addresses"), "{}", answers(&u).0);
    u
}

#[test]
fn a_put_answers_a_cell_at_its_own_home_only() {
    let u = put_of_4_and_5("cells-put-home");
    for (name, unit) in [("c.csv", "4"), ("d.csv", "5")] {
        let text = one_more("Unit No", &[unit]).replace("12 Sample St", "99 Other Rd");
        collect(&u, "leases", &[(name, &text)]);
    }
    let out = answers(&u).0;
    let named = "c.csv row 2 and d.csv row 2 (2019-01-01 to 2020-06-30, Unit No)";
    assert!(out.contains(named), "{out}");
}

#[test]
fn a_put_answers_a_cell_in_its_own_column_only() {
    let u = put_of_4_and_5("cells-put-column");
    for (name, floor) in [("c.csv", "4"), ("d.csv", "5")] {
        collect(&u, "leases", &[(name, &one_more("Floor", &[floor]))]);
    }
    let out = answers(&u).0;
    let named = "c.csv row 2 and d.csv row 2 (2019-01-01 to 2020-06-30, Floor)";
    assert!(out.contains(named), "{out}");
}

#[test]
fn two_columns_with_one_compared_name_are_both_compared() {
    let row = |v: &str| format!("{PLAIN_HOME},{v}");
    let head = "Unit No,UnitNo";
    let (_, _, out) = two_files("cell-twice", (head, &row("4,7")), (head, &row("5,7")));
    assert!(held(&out, "addresses"), "{out}");
}

#[test]
fn headings_made_of_signs_only_stay_apart() {
    let row = |v: &str| format!("{PLAIN_HOME},{v}");
    let (_, saved, out) = two_files("cell-signs", ("#", &row("4")), ("?", &row("5")));
    assert!(saved == 1 && !held(&out, "addresses"), "{out}");
    let (_, _, out) = two_files("cell-sign", ("#", &row("4")), ("#", &row("5")));
    assert!(held(&out, "addresses"), "{out}");
}

/// One home in two files is one saved row. The fuller spelling that takes the place of the
/// other is no removal while a file still gives the other. A file that is written again with
/// another spelling blocks, as before, and so does another unit.
#[test]
fn a_home_written_another_way_is_not_a_removed_row() {
    let home = |address: &str, code: &str| {
        format!("{HOME_HEAD}{OLD_DAYS},{address},Town,Freedonia,{code}\n")
    };
    for (tag, second, name, gone) in [
        ("respelt-export", "12 Sample Street", "b.csv", false),
        ("respelt-file", "12 Sample Street", "a.csv", true),
        ("other-unit", "12 Sample Street Unit 5", "a.csv", true),
    ] {
        let u = user(tag);
        collect(&u, "leases", &[("a.csv", &home("12 Sample St", ""))]);
        // The fuller row takes the place of the saved one.
        let said = collect(&u, "leases", &[(name, &home(second, "A1A 1A1"))]);
        let out = answers(&u).0;
        let seen = format!("{said}{out}").contains("not in your list any more");
        assert_eq!(seen, gone, "{tag}: {said}{out}");
    }
}
