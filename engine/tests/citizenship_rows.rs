//! Lease and LinkedIn files (issue #35): every row of a file is saved or named, and `answers`
//! is not ready while a named row is open. Each random row carries what must happen to it,
//! decided here from how the row was made, never by asking the reader. Synthetic data only.
use chrono::NaiveDate;
use paperbeaver::paperwork::citizenship::{answers as A, draft as D, judge};
use serde_json::{Value, json};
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
    run(u, &args.iter().map(String::as_str).collect::<Vec<_>>()).0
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
    match r.n(24) {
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
    let mut lines: Vec<String> = vec![];
    let mut rows = vec![];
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
        lines.push(shown.join(","));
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
        match r.n(16) {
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
        if unknown || headless {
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
    let mut bad = vec![];
    let u = user(&format!("property-{name}"));
    for seed in 1..=seeds {
        let _ = std::fs::remove_dir_all(&u);
        std::fs::create_dir_all(&u).unwrap();
        let mut r = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        let f = file(&mut r, kind);
        collect(&u, command, &[(name, &f.text)]);
        let (out, code) = answers(&u);
        let saved = draft(&u)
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
        collect(&u, command, &[(name, fixed)]);
        let (out, _) = answers(&u);
        if blocked(&out, list) || !named(&out, name).is_empty() {
            wrong.push("the warning stays after the file is fixed".into());
        }
        if !wrong.is_empty() {
            bad.push(format!("seed {seed}: {}\n{:?}", wrong.join("; "), f.text));
        }
    }
    assert!(
        bad.is_empty(),
        "{} of {seeds} files fail, first:\n{}",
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
    a.remove("_rows");
    D::write_answers(&file, &a).unwrap();
    let (out, code) = answers(&u);
    assert!(code != 0 && out.contains("older version"), "{out}");
    assert_eq!(a.get("_sources").unwrap()["addresses"], json!("leases"));
    collect(&u, "linkedin", &[("Positions.csv", JOBS)]);
    collect(&u, "leases", &[("leases.csv", LEASES)]);
    let (out, code) = answers(&u);
    assert_eq!(code, 0, "{out}");
}
