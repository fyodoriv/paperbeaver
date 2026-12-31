//! Citizenship application (ported from sidequest): the answers judge catches each seeded
//! defect in a synthetic person's answers, the collectors read synthetic sources, the
//! draft is sealed, and no canary (fake UCI, SIN, passport number, name) is ever printed.
use chrono::NaiveDate;
use paperbeaver::paperwork::citizenship::{answers as A, collect as C, draft as D, judge};
use paperbeaver::paperwork::cli::Owner;
use paperbeaver::paperwork::presence;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

const TODAY: &str = "2026-11-07";
static HOME: OnceLock<PathBuf> = OnceLock::new();

/// One test home, test key and temp folder for the whole binary (set once: no env races).
/// The judge also looks for leftover answer files in the temp folder, so the tests use an
/// empty one of their own: a file in the computer's shared folder must not fail them.
fn env() -> PathBuf {
    HOME.get_or_init(|| {
        let tmp = std::env::temp_dir().join(format!("paperbeaver-cz-{}", std::process::id()));
        let home = tmp.join("home");
        std::fs::create_dir_all(&home).unwrap();
        // SAFETY: set once, before any test reads them.
        unsafe {
            std::env::set_var("TMPDIR", &tmp);
            std::env::set_var("PAPERBEAVER_PRIVATE", &home);
            std::env::set_var("PAPERBEAVER_SETTINGS", tmp.join("settings"));
            std::env::set_var("PAPERBEAVER_TEST_VAULT_KEY", "ab".repeat(32));
            // Report tests read the page right away. Give their detached timers a short life.
            std::env::set_var("PAPERBEAVER_EVIDENCE_TTL_SECS", "3");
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
/// Deletes these folders when it goes out of scope.
struct Gone([PathBuf; 2]);
impl Drop for Gone {
    fn drop(&mut self) {
        for d in &self.0 {
            let _ = std::fs::remove_dir_all(d);
        }
    }
}
fn day(s: &str) -> NaiveDate {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
}
fn run(u: &Path, args: &[&str]) -> Result<(String, i32), String> {
    let a: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    judge::run(&a, u, day(TODAY))
}

const UCI: &str = "0000000042";
const SIN: &str = "046454286";
const PASSNO: &str = "X0CANARY";

fn base() -> A::Answers {
    let v = json!({
        "method": "online", "service_language": "English", "accommodation": "none",
        "uci": UCI, "name": {"family": "Canaryson", "given": "Alex"}, "other_names": [],
        "name_changed_since_pr": false, "marital_status": "single",
        "birth_date": "1990-04-02", "pr_date": "2024-01-10", "sign_date": "2030-06-01",
        "contact": {"address": "1 Example Street, Apt 2", "postal_code": "A1A 1A1",
                    "phone": "+1 555 010 0000", "email": "alex@example.com"},
        "temp_periods": [],
        "trips": [
            {"left": "2026-07-01", "returned": "2026-07-20", "country": "Freedonia"},
            {"left": "2028-12-20", "returned": "2029-01-05", "country": "Sylvania"}],
        "addresses": [
            {"from": "2027-05-01", "to": "present", "address": "1 Example Street, Apt 2", "city": "Toronto", "country": "Canada", "postal_code": "A1A 1A1"},
            {"from": "2023-09-01", "to": "2027-04-30", "address": "9 Sample Avenue", "city": "Toronto", "country": "Canada", "postal_code": "A1A 1B1"}],
        "activities": [{"from": "2023-06-01", "to": "present", "what": "software developer", "organization": "Example Corp", "city": "Toronto", "country": "Canada"}],
        "taxes": {"sin": SIN, "years": ([2025, 2026, 2027, 2028, 2029].iter().map(|y| json!({"year": y, "required": true, "filed": true})).collect::<Vec<_>>()), "cra_consent": true},
        "other_status": [{"country": "Freedonia", "status": "citizen"}],
        "passports": [{"number": PASSNO, "country": "Freedonia", "issued": "2022-01-01", "expires": "2032-01-01"}],
        "ids": ["pr-card", "drivers-licence"], "language_proof": "celpip",
        "prohibitions_none": true, "representative": false, "police_certificates": [],
        "certificate": "electronic", "consent_mp": false, "consent_electors": true, "city": "Toronto"
    });
    v.as_object().unwrap().clone()
}
fn bad(a: &A::Answers) -> Vec<String> {
    A::judge_answers(a, TODAY)
        .into_iter()
        .filter(|f| f.level != "OK")
        .map(|f| format!("{} {}: {}", f.level, f.id, f.msg))
        .collect()
}
fn ids(a: &A::Answers) -> Vec<String> {
    bad(a)
        .iter()
        .map(|s| s.split(':').next().unwrap().to_string())
        .collect()
}
fn at<'a>(a: &'a mut A::Answers, k: &str) -> &'a mut Value {
    a.get_mut(k).unwrap()
}

#[test]
fn passes_the_synthetic_example() {
    assert_eq!(bad(&base()), Vec::<String>::new());
}

#[test]
fn catches_each_seeded_defect() {
    type M = fn(&mut A::Answers);
    let cases: &[(M, &str)] = &[
        (
            |a| at(a, "addresses")[1]["to"] = json!("2027-03-31"),
            "FAIL addresses",
        ),
        (
            |a| at(a, "activities")[0]["from"] = json!("2026-01-01"),
            "FAIL activities",
        ),
        (
            |a| {
                at(a, "trips").as_array_mut().unwrap().push(
                    json!({"left": "2025-07-01", "returned": "2027-12-01", "country": "Sylvania"}),
                );
                a.insert(
                    "police_certificates".into(),
                    json!([{"country": "Sylvania", "issued": "2028-01-15"}]),
                );
            },
            "FAIL presence",
        ),
        (
            |a| {
                a.insert("sign_date".into(), json!("2026-12-01"));
            },
            "FAIL presence",
        ),
        (
            |a| {
                at(a, "trips").as_array_mut().unwrap().push(
                    json!({"left": "2027-01-01", "returned": "2027-08-01", "country": "Freedonia"}),
                )
            },
            "FAIL police",
        ),
        (
            |a| {
                a.insert("uci".into(), json!("12345"));
            },
            "FAIL uci",
        ),
        (
            |a| {
                a.insert("language_proof".into(), json!("none"));
            },
            "FAIL language_proof",
        ),
        (
            |a| {
                for y in at(a, "taxes")["years"].as_array_mut().unwrap() {
                    let yr = y["year"].as_i64().unwrap();
                    y["filed"] = json!(yr >= 2028);
                }
            },
            "FAIL taxes",
        ),
        (
            |a| at(a, "passports")[0]["issued"] = json!("2027-01-01"),
            "WARN passports",
        ),
        (
            |a| {
                a.insert("ids".into(), json!(["pr-card", "foreign-passport"]));
            },
            "FAIL ids",
        ),
    ];
    for (m, want) in cases {
        let mut a = base();
        m(&mut a);
        assert!(ids(&a).contains(&want.to_string()), "{want}: {:?}", bad(&a));
    }
}

#[test]
fn early_sign_day_names_the_earliest_and_past_fails() {
    let mut a = base();
    a.insert("sign_date".into(), json!("2026-12-01"));
    let m = bad(&a)
        .into_iter()
        .find(|f| f.starts_with("FAIL presence"))
        .unwrap();
    assert!(
        regex::Regex::new(r"earliest sign day \d{4}-\d{2}-\d{2}")
            .unwrap()
            .is_match(&m)
    );
    let f = A::judge_answers(&base(), "2031-01-01");
    assert!(f.iter().any(|x| x.id == "sign_date" && x.level == "FAIL"));
}

#[test]
fn missing_answers_become_questions() {
    let mut a = base();
    a.remove("uci");
    a.remove("trips");
    let asks: Vec<_> = A::judge_answers(&a, TODAY)
        .into_iter()
        .filter(|x| x.level == "ASK")
        .collect();
    assert_eq!(
        asks.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(),
        ["uci", "trips"]
    );
    assert!(asks[0].msg.contains("PR card"));
    let all = A::judge_answers(&Default::default(), TODAY);
    assert_eq!(
        all.iter().filter(|x| x.level == "ASK").count(),
        A::questions().len()
    );
}

#[test]
fn older_than_55_needs_no_language_and_yes_text_counts() {
    let mut a = base();
    a.insert("birth_date".into(), json!("1970-01-01"));
    a.insert("language_proof".into(), json!("none"));
    a.insert("consent_mp".into(), json!("no"));
    at(&mut a, "taxes")["cra_consent"] = json!("yes");
    assert_eq!(bad(&a), Vec::<String>::new());
    a.insert("consent_mp".into(), json!("maybe"));
    assert!(ids(&a).contains(&"FAIL consent_mp".to_string()));
    // An unquoted UCI or SIN (a number) fails with a fix.
    a.insert("uci".into(), json!(42));
    assert!(
        bad(&a)
            .iter()
            .any(|m| m.starts_with("FAIL uci") && m.contains("in quotes"))
    );
}

#[test]
fn a_home_elsewhere_between_two_touching_trips_does_not_split_them() {
    let a: A::Answers = serde_json::from_value(serde_json::json!({
        "sign_date": "2027-01-01",
        "trips": [
            {"left": "2025-01-01", "returned": "2025-04-11", "country": "Mexico"},
            {"left": "2025-04-11", "returned": "2025-07-20", "country": "Mexico"},
        ],
        "addresses": [{"from": "2025-03-01", "to": "2025-03-05", "country": "Peru"}],
    }))
    .unwrap();
    assert_eq!(
        A::police_countries(&a).need,
        [("Mexico".to_string(), "2025-07-20".to_string())]
    );
}

#[test]
fn a_needed_police_certificate_fails_with_an_empty_list_and_no_addresses() {
    let mut a: A::Answers = serde_json::from_value(serde_json::json!({
        "sign_date": "2027-01-01",
        "trips": [{"left": "2025-01-01", "returned": "2025-08-01", "country": "Mexico"}],
        "police_certificates": [],
    }))
    .unwrap();
    for addresses in [None, Some(json!([]))] {
        if let Some(x) = addresses {
            a.insert("addresses".into(), x);
        }
        let found = A::judge_answers(&a, "2026-12-01");
        let police: Vec<_> = found.iter().filter(|f| f.id == "police").collect();
        // The country is named, and so is what cannot be told: the homes are not there.
        assert!(
            police.len() == 2
                && police[0].level == "WARN"
                && police[0].msg.contains("cannot tell")
                && police[0].msg.contains("`addresses` is missing")
                && police[1].level == "FAIL"
                && police[1].msg.contains("Mexico"),
            "{:?}",
            police.iter().map(|f| &f.msg).collect::<Vec<_>>()
        );
    }
    // With no trip that long and no addresses, nothing says that none is needed.
    a.remove("addresses");
    a.insert("trips".into(), json!([]));
    let found = A::judge_answers(&a, "2026-12-01");
    let police: Vec<_> = found.iter().filter(|f| f.id == "police").collect();
    assert!(
        police.len() == 1 && police[0].level == "WARN" && police[0].msg.contains("cannot tell")
    );
}

#[test]
fn a_date_far_in_the_future_fails_and_gives_no_sign_day() {
    for key in ["pr_date", "sign_date", "birth_date"] {
        let mut a = base();
        a.insert(key.into(), json!("9999-12-31"));
        let found = A::judge_answers(&a, "2026-12-01");
        assert!(
            found
                .iter()
                .any(|f| f.id == key && f.level == "FAIL" && f.msg.contains("1900 to 2100")),
            "{key}"
        );
        let odd: Vec<&str> = found
            .iter()
            .map(|f| f.msg.as_str())
            .filter(|m| m.contains("+1"))
            .collect();
        assert!(odd.is_empty(), "{key}: {odd:?}");
    }
    assert!(presence("9999-12-31", "2026-12-01", &[], &[], "2026-12-01").is_none());
    assert!(presence("2023-01-01", "9999-12-31", &[], &[], "2026-12-01").is_none());
    let p = presence("2100-12-31", "2100-12-31", &[], &[], "2026-12-01").unwrap();
    // A day after 2100 is one the tool refuses, so none is named.
    assert!(p.earliest.is_none());
}

#[test]
fn police_skips_origin_before_pr_but_not_after() {
    let mut a = base();
    // Lived in Freedonia right before PR: no certificate for that time.
    at(&mut a, "addresses").as_array_mut().unwrap().push(
        json!({"from": "2020-01-01", "to": "2023-08-31", "address": "x", "city": "y", "country": "Freedonia"}),
    );
    a.insert("pr_date".into(), json!("2023-09-01"));
    assert!(A::police_countries(&a).need.is_empty());
    // Another country with 183+ days in a row is needed.
    at(&mut a, "trips")
        .as_array_mut()
        .unwrap()
        .push(json!({"left": "2027-01-01", "returned": "2027-07-02", "country": "Sylvania"}));
    assert_eq!(
        A::police_countries(&a).need,
        vec![("Sylvania".into(), "2027-07-02".into())]
    );
}

#[test]
fn gaps_find_uncovered_days_and_present_runs_to_sign() {
    let s = |f: &str, t: &str| (f.to_string(), t.to_string());
    let g = A::gaps(
        &[s("2020-01-01", "2020-01-10"), s("2020-01-15", "present")],
        "2020-01-01",
        "2020-02-01",
        "2020-02-01",
    );
    assert_eq!(g, vec![s("2020-01-11", "2020-01-14")]);
    assert_eq!(
        A::gaps(&[], "2020-01-01", "2020-01-02", "x"),
        vec![s("2020-01-01", "2020-01-02")]
    );
}

#[test]
fn screen_matches_other_formats_and_never_echoes() {
    let f = |l: &str, v: &str| (l.to_string(), v.to_string());
    let r = A::judge_screen(
        &[
            f("UCI", "0000-0000-42"),
            f("Date of birth", "April 2, 1990"),
            f("Telephone", "555 010 0000"),
            f("Telephone type", "mobile"),
            f("Postal code", "a1a1a1"),
            f("Family name", "Wrongname"),
            f("Given name", ""),
            f("Other family name", "x"),
            f("Member of Parliament consent", "No"),
        ],
        &base(),
    );
    let lv: Vec<&str> = r.iter().map(|x| x.level).collect();
    assert_eq!(
        lv,
        [
            "MATCH", "MATCH", "MATCH", "UNKNOWN", "MATCH", "MISMATCH", "EMPTY", "UNKNOWN", "MATCH"
        ]
    );
    assert!(
        r.iter()
            .all(|x| !x.msg.contains("Canaryson") && !x.msg.contains(UCI))
    );
}

#[test]
fn parsers_read_csv_months_mrz_and_pr_card() {
    let rows = C::csv("Notes:\n\"a\",b\n\"x, y\",\"he said \"\"hi\"\"\"\n");
    assert_eq!(C::cell(&rows[0], "a"), Some("x, y"));
    assert_eq!(C::cell(&rows[0], "b"), Some("he said \"hi\""));
    assert_eq!(C::day("Mar 2022", false).as_deref(), Some("2022-03-01"));
    assert_eq!(C::day("Feb 2024", true).as_deref(), Some("2024-02-29"));
    assert_eq!(C::day("2021", true).as_deref(), Some("2021-12-31"));
    let m = C::parse_mrz(PASSPORT, TODAY).unwrap();
    assert!(m.valid && m.passport);
    assert_eq!(
        (m.number.as_str(), m.birth.as_deref()),
        ("L898902C3", Some("1974-08-12"))
    );
    assert!(
        !C::parse_mrz(&PASSPORT.replace("L898902C36", "L898902C46"), TODAY)
            .unwrap()
            .valid
    );
    let (p, v) = C::parse_pr_card(PR_CARD, TODAY);
    assert_eq!(v, Some(true));
    assert_eq!(p["uci"], json!("0000000000"));
    assert_eq!(p["pr_date"], json!("2021-06-01"));
    assert_eq!(p["birth_date"], json!("1974-08-12"));
}

#[test]
fn stays_join_into_trips_and_cra_reads_years() {
    let stays = C::parse_nomads(NOMADS).unwrap().stays;
    let trips = C::trips_from_stays(&stays);
    assert_eq!(trips.len(), 2);
    assert_eq!(trips[1]["country"], json!("Mexico, United States"));
    assert_eq!(trips[1]["stays"].as_array().unwrap().len(), 2);
    let t = C::parse_cra("Tax year 2023 Assessed on 2024-04-15\n2022 Not filed\n");
    let ys = t["taxes"]["years"].as_array().unwrap();
    assert_eq!(
        ys[0],
        json!({"year": 2022, "required": false, "filed": false})
    );
    assert_eq!(ys[1]["filed"], json!(true));
}

#[test]
fn merge_keeps_the_owners_answers_and_refreshes_its_own() {
    let mut a = A::Answers::new();
    a.insert("city".into(), json!("Mine"));
    let part = json!({"city": "Toronto", "uci": "1"})
        .as_object()
        .unwrap()
        .clone();
    let (n, added, kept) = D::merge(&a, &part, "leases", Some(TODAY), &[0xab; 32]);
    assert_eq!(
        (n["city"].clone(), added, kept),
        (
            json!("Mine"),
            vec!["uci".to_string()],
            vec!["city".to_string()]
        )
    );
    let part2 = json!({"uci": "2"}).as_object().unwrap().clone();
    let (n2, ..) = D::merge(&n, &part2, "pr-card", None, &[0xab; 32]);
    assert_eq!(n2["uci"], json!("2"));
    // An edit of a collected value survives the next collect.
    let mut e = n2.clone();
    e.insert("uci".into(), json!("3"));
    let (n3, _, kept) = D::merge(&e, &part2, "pr-card", None, &[0xab; 32]);
    assert_eq!(
        (n3["uci"].clone(), kept),
        (json!("3"), vec!["uci".to_string()])
    );
}

fn sources(dir: &Path) {
    std::fs::create_dir_all(dir).unwrap();
    for (n, t) in [
        (
            "Email Addresses.csv",
            "Email Address,Confirmed,Primary,Updated On\nanna@example.com,Yes,Yes,1/1/20\n",
        ),
        (
            "PhoneNumbers.csv",
            "Extension,Number,Type\n,+1 555 010 0000,Mobile\n",
        ),
        (
            "Positions.csv",
            "Company Name,Title,Description,Location,Started On,Finished On\nExample Corp,Software Developer,\"Builds things, ships them\",\"Toronto, Ontario, Canada\",Mar 2022,\nSample Inc,Developer,,\"Toronto, Ontario, Canada\",Jan 2019,Feb 2022\n",
        ),
        (
            "cra-tax-returns.txt",
            &format!(
                "CRA My Account - Tax returns (synthetic)\nSocial insurance number: {SIN}\n2021 Assessed\n2022 Assessed\n2023 Reassessed\n2024 Assessed\n2025 Assessed\n"
            ),
        ),
        (
            "drivers-licence.txt",
            "ONTARIO DRIVER'S LICENCE  Class G  (synthetic)\n",
        ),
        (
            "language-celpip.txt",
            "CELPIP-General Official Score Report (synthetic). Listening 9 Speaking 8\n",
        ),
        (
            "leases.csv",
            "from,to,address,city,country,postal_code\n2023-05-01,present,1 Example Street Apt 2,Toronto,Canada,A1A 1A1\n2019-01-01,2023-04-30,9 Sample Avenue,Toronto,Canada,A1A 1B1\n",
        ),
        ("nomads.json", NOMADS),
        ("passport.txt", PASSPORT),
        ("pr-card.txt", PR_CARD),
        (
            "separation-agreement.txt",
            "SEPARATION AGREEMENT (synthetic). Date of separation: 2025-02-01.\n",
        ),
    ] {
        std::fs::write(dir.join(n), t).unwrap();
    }
}

#[test]
fn collect_all_fills_95_percent_sealed_and_prints_no_canary() {
    let u = user("collect");
    let src = u.join("scratch-sources");
    sources(&src);
    let (o1, _) = run(&u, &["collect-all", src.to_str().unwrap()]).unwrap();
    let (o2, _) = run(&u, &["status"]).unwrap();
    let (js, _) = run(&u, &["status", "--json"]).unwrap();
    let pct = serde_json::from_str::<Value>(&js).unwrap()["coverage"]["pct"]
        .as_f64()
        .unwrap();
    assert!(pct >= 95.0, "{pct}: {o2}");
    let file = D::answers_file(&u);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(&file).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
    // Sealed: the SIN is not on disk in plain text.
    let raw = std::fs::read(&file).unwrap();
    assert!(!raw.windows(SIN.len()).any(|w| w == SIN.as_bytes()));
    let a = D::read_answers(&file).unwrap();
    assert_eq!(a["taxes"]["sin"], json!(SIN));
    let (police, _) = run(&u, &["police"]).unwrap();
    let (versions, _) = run(&u, &["versions"]).unwrap();
    let (shown, _) = run(&u, &["show"]).unwrap();
    let (report, _) = run(&u, &["report"]).unwrap();
    assert!(police.contains("no police certificate needed"), "{police}");
    assert!(versions.contains(".sqv"));
    assert!(shown.contains("hidden: an ID number"));
    // Everything a collector writes is a known field.
    assert!(!shown.contains("not shown"), "{shown}");
    for secret in [
        SIN,
        "0000000000",
        "L898902C3",
        "ERIKSSON",
        "anna@example.com",
    ] {
        for o in [&o1, &o2, &js, &police, &versions, &report] {
            assert!(!o.contains(secret), "{secret} leaked in: {o}");
        }
    }
    // An agent sees the answers it needs (names too), but no ID number.
    for id in [SIN, "0000000000", "L898902C3"] {
        assert!(!shown.contains(id), "{id} leaked in show");
    }
    // The evidence page: written under the user's folder, mode 600, path printed.
    let page = D::citizenship_dir(&u).join("evidence.html");
    assert!(report.contains(&page.display().to_string()));
    let html = std::fs::read_to_string(&page).unwrap();
    assert!(html.contains("default-src 'none'") && html.contains("id=\"q-trips\""));
}

#[test]
fn put_seals_owner_answers_and_removes_its_scratch_file() {
    let u = user("put");
    let scratch = env().join("put-scratch.toml");
    std::fs::write(&scratch, format!("uci = \"{UCI}\"\nsign_date = 2030-06-01\nname = {{ family = \"Canaryson\", given = \"Alex\" }}\n")).unwrap();
    let (o, code) = run(&u, &["put", scratch.to_str().unwrap()]).unwrap();
    assert_eq!(code, 0);
    assert_eq!(o, "put: name, sign_date, uci");
    assert!(!scratch.exists());
    let a = D::read_answers(&D::answers_file(&u)).unwrap();
    assert_eq!(
        (a["sign_date"].clone(), a["_sources"]["uci"].clone()),
        (json!("2030-06-01"), json!("owner"))
    );
    // A bad file stays, so nothing typed is lost; the draft itself is refused and kept.
    std::fs::write(&scratch, "not = = toml").unwrap();
    assert!(run(&u, &["put", scratch.to_str().unwrap()]).is_err());
    assert!(scratch.exists());
    let f = D::answers_file(&u);
    assert!(run(&u, &["put", f.to_str().unwrap()]).is_err());
    assert!(f.exists());
    let (q, _) = run(&u, &["questions"]).unwrap();
    assert!(q.starts_with("25 questions for you:"), "{q}");
    // A round trip of the full example through TOML keeps every answer.
    let b = base();
    assert_eq!(D::parse_toml(&D::to_toml(&b)).unwrap(), b);
}

#[test]
fn proofs_are_sealed_and_inlined_in_the_report() {
    let u = user("proof");
    let scratch = env().join("proof-scratch.toml");
    std::fs::write(&scratch, "city = \"Toronto\"\n").unwrap();
    run(&u, &["put", scratch.to_str().unwrap()]).unwrap();
    let img = env().join("shot.png");
    std::fs::write(&img, b"\x89PNG-not-really-CANARYPIXELS").unwrap();
    let (o, _) = run(
        &u,
        &[
            "proof",
            "city",
            img.to_str().unwrap(),
            "--source",
            "lease page",
            "--url",
            "javascript:alert(1)",
        ],
    )
    .unwrap_or_else(|e| (e, 2));
    assert!(o.contains("web address"), "{o}");
    let (o, code) = run(
        &u,
        &[
            "proof",
            "city",
            img.to_str().unwrap(),
            "--source",
            "lease page",
        ],
    )
    .unwrap();
    assert_eq!(code, 0, "{o}");
    let proofs = D::proofs_dir(&D::answers_file(&u));
    let names: Vec<String> = std::fs::read_dir(&proofs)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    assert!(names.iter().all(|n| n.ends_with(".sqv")), "{names:?}");
    assert!(
        D::read_proof(&D::answers_file(&u), "../x.png")
            .unwrap()
            .is_none()
    );
    run(&u, &["report"]).unwrap();
    let html = std::fs::read_to_string(D::citizenship_dir(&u).join("evidence.html")).unwrap();
    assert_eq!(html.matches("data:image/png;base64,").count(), 1);
    assert!(html.contains("lease page"));
    assert_eq!(judge::base64(b"hello"), "aGVsbG8=");
}

const PASSPORT: &str = "Specimen passport (ICAO 9303 sample, synthetic)\nDate of issue 2018-04-16\nP<UTOERIKSSON<<ANNA<MARIA<<<<<<<<<<<<<<<<<<<\nL898902C36UTO7408122F1204159ZE184226B<<<<<10\n";
const PR_CARD: &str = "PERMANENT RESIDENT CARD / CARTE DE RESIDENT PERMANENT\nUCI/IUC 0000-0000-00\nPR since / RP depuis 2021 06 01\nI<UTOD231458907<<<<<<<<<<<<<<<\n7408122F1204159UTO<<<<<<<<<<<6\nERIKSSON<<ANNA<MARIA<<<<<<<<<<\n";
const NOMADS: &str = r#"{"trips": [
 {"date_start": "2020-01-01", "date_end": "2021-05-20", "place": "Toronto", "country": "Canada"},
 {"date_start": "2021-05-21", "date_end": "2021-05-31", "place": "Mexico City", "country": "Mexico"},
 {"date_start": "2021-06-01", "date_end": "2024-02-09", "place": "Toronto", "country": "Canada"},
 {"date_start": "2024-02-10", "date_end": "2024-02-20", "place": "Cancun", "country": "Mexico"},
 {"date_start": "2024-02-20", "date_end": "2024-03-01", "place": "Austin", "country": "United States"},
 {"date_start": "2024-03-02", "date_end": "2026-11-01", "place": "Toronto", "country": "Canada"}]}"#;

/// Writes the synthetic example as the sealed draft of a new user.
fn with_draft(tag: &str) -> PathBuf {
    let u = user(tag);
    let scratch = env().join(format!("{tag}-scratch.toml"));
    std::fs::write(&scratch, D::to_toml(&base())).unwrap();
    run(&u, &["put", scratch.to_str().unwrap()]).unwrap();
    u
}

#[test]
fn ready_answers_say_yes_and_exit_0() {
    let u = with_draft("ready");
    let (o, code) = run(&u, &["answers"]).unwrap();
    assert!(o.contains("ready: yes"), "{o}");
    assert_eq!(code, 0);
    let (shown, _) = run(&u, &["show"]).unwrap();
    assert!(!shown.contains("not shown"), "{shown}");
    for c in [UCI, SIN, PASSNO] {
        assert!(!o.contains(c), "canary printed");
    }
}

#[test]
fn a_screen_field_that_differs_exits_1_and_never_echoes() {
    let u = with_draft("screen-cli");
    let screen = env().join("screen-cli.json");
    let ok = json!({"fields": [{"label": "UCI", "value": UCI}]});
    std::fs::write(&screen, ok.to_string()).unwrap();
    let (_, code) = run(&u, &["screen", screen.to_str().unwrap()]).unwrap();
    assert_eq!(code, 0, "a matching screen passes");
    let bad = json!({"fields": [{"label": "UCI", "value": "0000000099"}, {"label": "Family name", "value": ""}]});
    std::fs::write(&screen, bad.to_string()).unwrap();
    let (o, code) = run(&u, &["screen", screen.to_str().unwrap()]).unwrap();
    assert_eq!(code, 1, "{o}");
    assert!(o.contains("MISMATCH") && o.contains("EMPTY"), "{o}");
    assert!(
        !o.contains(UCI) && !o.contains("0000000099"),
        "a value was echoed: {o}"
    );
}

#[test]
fn an_answers_file_others_can_read_fails() {
    use std::os::unix::fs::PermissionsExt;
    let u = user("open-file");
    let f = env().join("open-answers.toml");
    std::fs::write(&f, D::to_toml(&base())).unwrap();
    std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o644)).unwrap();
    let (o, code) = run(&u, &["answers", f.to_str().unwrap()]).unwrap();
    assert_eq!(code, 1);
    assert!(o.contains("FAIL file: others can read"), "{o}");
    std::fs::remove_file(&f).unwrap();
}

#[test]
fn show_reveal_outside_a_terminal_shows_nothing() {
    let u = with_draft("reveal");
    let e = run(&u, &["show", "--reveal"]).unwrap_err();
    assert!(e.contains("only in your own terminal"), "{e}");
    let (o, _) = run(&u, &["show"]).unwrap();
    assert!(
        !o.contains(UCI) && !o.contains(SIN),
        "show printed an ID number"
    );
}

/// A terminal is not proof of the owner: macOS says no (or cannot ask), so no ID number
/// comes out. `presence::replace` is for this thread only, so no real prompt can show.
fn refused_without_the_owner(u: &Path, args: &[&str]) {
    let a: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    presence::replace(Some(Box::new(|_| false)));
    let mut typed = |_: &str| Some("reveal".to_string());
    let mut owner = Owner {
        terminal: true,
        ask: &mut typed,
    };
    let r = judge::run_as(&a, u, day(TODAY), &mut owner);
    presence::replace(None);
    // `Err` is exit 2 (`app::run`).
    let e = r.expect_err("ran without the owner");
    assert!(e.contains("did not confirm you"), "{e}");
    for secret in [UCI, SIN, PASSNO, "Canaryson"] {
        assert!(!e.contains(secret), "{secret} leaked in: {e}");
    }
}

#[test]
fn show_reveal_without_the_owner_shows_nothing() {
    let u = with_draft("reveal-denied");
    refused_without_the_owner(&u, &["show", "--reveal"]);
}

#[test]
fn report_without_the_owner_writes_no_page() {
    let u = with_draft("report-denied");
    refused_without_the_owner(&u, &["report"]);
    assert!(!D::citizenship_dir(&u).join("evidence.html").exists());
}

#[test]
fn restore_brings_back_an_older_draft_and_keeps_the_newer_one() {
    let u = with_draft("restore");
    let scratch = env().join("restore-scratch.toml");
    std::fs::write(&scratch, "city = \"CanaryNewTown\"\n").unwrap();
    run(&u, &["put", scratch.to_str().unwrap()]).unwrap();
    let (v, _) = run(&u, &["versions"]).unwrap();
    let names: Vec<&str> = v.lines().filter(|l| l.ends_with(".sqv")).collect();
    assert!(!names.is_empty(), "{v}");
    let before = names.len();
    let (o, code) = run(&u, &["restore", names[0]]).unwrap();
    assert_eq!(code, 0, "{o}");
    let (v2, _) = run(&u, &["versions"]).unwrap();
    assert!(
        v2.lines().filter(|l| l.ends_with(".sqv")).count() > before,
        "the newer draft was not kept"
    );
    assert!(run(&u, &["restore", "no-such-version.sqv"]).is_err());
}

#[test]
fn an_old_evidence_page_is_removed_by_the_next_run() {
    let u = with_draft("ttl");
    run(&u, &["report"]).unwrap();
    let page = D::citizenship_dir(&u).join("evidence.html");
    assert!(page.exists());
    // Older than either the test TTL or the production cap.
    let st = std::process::Command::new("touch")
        .args(["-t", "202001010000"])
        .arg(&page)
        .status()
        .unwrap();
    assert!(st.success());
    run(&u, &["status"]).unwrap();
    assert!(!page.exists(), "an old evidence page stayed on disk");
}

#[cfg(unix)]
#[test]
#[ignore = "run through scripts/probe-evidence-timers.py"]
fn synthetic_reports_release_cleanup_processes() {
    let mut created = 0;
    let mut refusals = 0;
    let users: Vec<_> = (0..50)
        .map(|i| {
            let u = user(&format!("timer-probe-{i}"));
            let answers = json!({"city": "Toronto"});
            D::write_answers(&D::answers_file(&u), answers.as_object().unwrap()).unwrap();
            u
        })
        .collect();
    for u in users {
        match run(&u, &["report"]) {
            Ok((_, 0)) if D::citizenship_dir(&u).join("evidence.html").is_file() => created += 1,
            Err(e) if e.contains("timer that removes the page could not start") => refusals += 1,
            _ => panic!("synthetic report did not create a page"),
        }
    }
    println!("Synthetic reports created: {created}; timer launch refusals: {refusals}");
    assert_eq!((created, refusals), (50, 0));
}

#[test]
fn template_never_writes_over_a_file() {
    let u = user("template");
    let f = env().join("template-out.toml");
    let _ = std::fs::remove_file(&f);
    let (o, code) = run(&u, &["template", "--out", f.to_str().unwrap()]).unwrap();
    assert_eq!(code, 0, "{o}");
    assert!(run(&u, &["template", "--out", f.to_str().unwrap()]).is_err());
    std::fs::remove_file(&f).unwrap();
}

// ---- found in a first real run (2026-11-22) ----

#[test]
fn put_of_part_of_a_section_keeps_the_rest_of_it() {
    let u = with_draft("put-part");
    let before = D::read_answers(&D::answers_file(&u)).unwrap();
    let years = before["taxes"]["years"].clone();
    assert!(years.as_array().is_some_and(|y| !y.is_empty()));
    let scratch = env().join("put-part-scratch.toml");
    std::fs::write(&scratch, "[taxes]\ncra_consent = false\n").unwrap();
    run(&u, &["put", scratch.to_str().unwrap()]).unwrap();
    let a = D::read_answers(&D::answers_file(&u)).unwrap();
    assert_eq!(a["taxes"]["cra_consent"], json!(false));
    assert_eq!(
        a["taxes"]["years"], years,
        "a partial save erased the tax years"
    );
    assert_eq!(a["taxes"]["sin"], before["taxes"]["sin"]);
    // A list is still replaced whole.
    std::fs::write(&scratch, "ids = [\"pr-card\"]\n").unwrap();
    run(&u, &["put", scratch.to_str().unwrap()]).unwrap();
    let a = D::read_answers(&D::answers_file(&u)).unwrap();
    assert_eq!(a["ids"], json!(["pr-card"]));
}

#[test]
fn pr_card_reads_a_two_digit_year_with_a_two_language_month() {
    for (line, want) in [
        ("PR since / RP depuis 01 JUN / JUIN 21", "2021-06-01"),
        ("PR since / RP depuis 30 SEPT/SEPT 23", "2023-09-30"),
        ("PR since / RP depuis 01 AUG / AOÛT 21", "2021-08-01"),
        ("PR since / RP depuis 5 Feb 2019", "2019-02-05"),
    ] {
        let card = PR_CARD.replace("PR since / RP depuis 2021 06 01", line);
        let (p, _) = C::parse_pr_card(&card, TODAY);
        assert_eq!(p.get("pr_date"), Some(&json!(want)), "{line}");
    }
}

#[test]
fn passport_reads_an_issue_date_written_with_dots() {
    let text = PASSPORT.replace("Date of issue 2018-04-16", "Date of issue 16.04.2018");
    let (p, v) = C::parse_passport(&text, TODAY);
    assert_eq!(v, Some(true));
    assert_eq!(p["passports"][0]["issued"], json!("2018-04-16"));
}

#[test]
fn nomads_reads_the_site_export_headers_and_refuses_an_empty_result() {
    let export = "\"Arrival date\",\"Departure date\",\"Duration in nights\",\"City\",\"Country\"\n\"2024-02-10\",\"2024-02-20\",\"10\",\"Cancun\",\"Mexico\"\n";
    let stays = C::parse_nomads(export).unwrap().stays;
    assert_eq!(stays.len(), 1);
    assert_eq!(
        (stays[0].from.as_str(), stays[0].country.as_str()),
        ("2024-02-10", "Mexico")
    );
    // A file with no readable stay must not replace the saved trips with nothing.
    let u = user("nomads-empty");
    let f = env().join("nomads-empty.csv");
    std::fs::write(&f, export).unwrap();
    run(&u, &["collect", "nomads", f.to_str().unwrap()]).unwrap();
    let trips = D::read_answers(&D::answers_file(&u)).unwrap()["trips"].clone();
    assert_eq!(trips.as_array().map(Vec::len), Some(1));
    std::fs::write(&f, "\"When\",\"Where\"\n\"2024-02-10\",\"Cancun\"\n").unwrap();
    let r = run(&u, &["collect", "nomads", f.to_str().unwrap()]);
    assert!(r.is_err(), "an empty result was saved: {r:?}");
    assert_eq!(
        D::read_answers(&D::answers_file(&u)).unwrap()["trips"],
        trips
    );
}

// ---- border days from nomads.com ----

#[test]
fn nomads_joins_a_short_gap_between_stays_abroad() {
    let trips = |csv: &str| C::trips_from_stays(&C::parse_nomads(csv).unwrap().stays);
    let head = "start,end,city,country\n";
    // A long flight with a stop: no stay in Canada in the 2-day gap.
    let flight =
        format!("{head}2025-02-01,2025-02-10,Cancun,Mexico\n2025-02-12,2025-02-20,Tokyo,Japan\n");
    let t = trips(&flight);
    assert_eq!(t.len(), 1, "{t:?}");
    assert_eq!(
        (t[0]["left"].clone(), t[0]["returned"].clone()),
        (json!("2025-02-01"), json!("2025-02-20"))
    );
    // A 3-day gap stays two trips, and so does a listed stay in Canada.
    let long = flight.replace("2025-02-12", "2025-02-13");
    assert_eq!(trips(&long).len(), 2);
    let home = format!("{flight}2025-02-11,2025-02-11,Toronto,Canada\n");
    assert_eq!(trips(&home).len(), 2);
}

#[test]
fn unchecked_nomads_border_days_are_warned_until_put() {
    let u = user("border");
    let f = env().join("border-nomads.csv");
    std::fs::write(
        &f,
        "start,end,city,country\n2025-02-01,2025-02-10,Cancun,Mexico\n2025-02-12,2025-02-20,Tokyo,Japan\n2025-06-01,2025-06-09,Austin,United States\n",
    )
    .unwrap();
    run(&u, &["collect", "nomads", f.to_str().unwrap()]).unwrap();
    let warns = || {
        let a = D::read_answers(&D::answers_file(&u)).unwrap();
        bad(&a)
            .into_iter()
            .filter(|m| m.starts_with("WARN trips"))
            .collect::<Vec<_>>()
    };
    let w = warns();
    assert_eq!(w.len(), 1, "{w:?}");
    assert!(w[0].contains("2 trips"), "{w:?}");
    assert!(w[0].contains("the trip(s) that left 2025-02-01"), "{w:?}");
    let scratch = env().join("border-put.toml");
    std::fs::write(
        &scratch,
        "[[trips]]\nleft = 2025-01-31\nreturned = 2025-02-20\ncountry = \"Mexico, Japan\"\n",
    )
    .unwrap();
    run(&u, &["put", scratch.to_str().unwrap()]).unwrap();
    // The border warning is gone. The stay the `put` left out is named.
    let w = warns();
    assert_eq!(w.len(), 1, "{w:?}");
    assert!(
        w[0].contains("2025-06-01 to 2025-06-09") && !w[0].contains("border days"),
        "{w:?}"
    );
}

// ---- review nits (2026-11-22) ----

#[test]
fn pr_card_reads_a_french_only_month() {
    let read = |line: &str| {
        let card = PR_CARD.replace("PR since / RP depuis 2021 06 01", line);
        C::parse_pr_card(&card, TODAY).0.get("pr_date").cloned()
    };
    for (line, want) in [
        ("RP depuis 01 JANV 21", "2021-01-01"),
        ("RP depuis 01 FÉVR 21", "2021-02-01"),
        ("RP depuis 01 MARS 21", "2021-03-01"),
        ("RP depuis 01 AVR 21", "2021-04-01"),
        ("RP depuis 01 MAI 21", "2021-05-01"),
        ("RP depuis 01 JUIN 21", "2021-06-01"),
        ("RP depuis 01 JUIL 2021", "2021-07-01"),
        ("RP depuis 01 AOÛT 21", "2021-08-01"),
        ("RP depuis 01 DÉC 20", "2020-12-01"),
    ] {
        assert_eq!(read(line), Some(json!(want)), "{line}");
    }
    // "JUI" could be June or July: never guess.
    assert_eq!(read("RP depuis 01 JUI 21"), None);
}

#[test]
fn nomads_with_one_unreadable_file_keeps_the_saved_trips_and_says_so() {
    let u = user("nomads-mixed");
    let head = "start,end,city,country\n";
    let good = env().join("mixed-good-nomads.csv");
    std::fs::write(
        &good,
        format!("{head}2024-02-10,2024-02-20,Cancun,Mexico\n"),
    )
    .unwrap();
    run(&u, &["collect", "nomads", good.to_str().unwrap()]).unwrap();
    let trips = D::read_answers(&D::answers_file(&u)).unwrap()["trips"].clone();
    std::fs::write(
        &good,
        format!("{head}2025-02-10,2025-02-20,Austin,United States\n"),
    )
    .unwrap();
    let bad_file = env().join("mixed-bad-nomads.csv");
    std::fs::write(&bad_file, "\"When\",\"Where\"\n\"2024-05-01\",\"Paris\"\n").unwrap();
    let r = run(
        &u,
        &[
            "collect",
            "nomads",
            good.to_str().unwrap(),
            bad_file.to_str().unwrap(),
        ],
    );
    let e = r.expect_err("a file was skipped with no note");
    assert!(e.contains("mixed-bad-nomads.csv"), "{e}");
    assert_eq!(
        D::read_answers(&D::answers_file(&u)).unwrap()["trips"],
        trips
    );
}

// The section rule stays (issue #4): `restore` hands a section back to the collectors.
#[test]
fn restore_hands_a_section_back_to_the_collectors() {
    let u = user("hand-back");
    let f = env().join("hand-back-Email Addresses.csv");
    let collect = |email: &str| {
        std::fs::write(&f, format!("Email Address,Primary\n{email},Yes\n")).unwrap();
        run(&u, &["collect", "linkedin", f.to_str().unwrap()]).unwrap();
        D::read_answers(&D::answers_file(&u)).unwrap()["contact"]["email"].clone()
    };
    assert_eq!(collect("one@example.com"), json!("one@example.com"));
    let scratch = env().join("hand-back.toml");
    std::fs::write(&scratch, "[contact]\nphone = \"+1 555 010 0001\"\n").unwrap();
    run(&u, &["put", scratch.to_str().unwrap()]).unwrap();
    // The whole section is now the owner's.
    assert_eq!(collect("two@example.com"), json!("one@example.com"));
    let (v, _) = run(&u, &["versions"]).unwrap();
    let before_put = v.lines().rfind(|l| l.ends_with(".sqv")).unwrap();
    run(&u, &["restore", before_put]).unwrap();
    assert_eq!(collect("two@example.com"), json!("two@example.com"));
}

#[test]
fn a_checklist_past_its_review_date_is_warned() {
    let warned = |day: &str| {
        A::judge_answers(&base(), day)
            .into_iter()
            .find(|f| f.id == "checklist" && f.level == "WARN")
    };
    assert!(warned("2027-03-29").is_none());
    let w = warned("2027-03-30").expect("no warning after the review date");
    assert!(w.msg.contains("10-2026"), "{}", w.msg);
    assert!(w.msg.contains("cit0007.html"), "{}", w.msg);
    // It does not wait for a sign day.
    assert!(
        A::judge_answers(&Default::default(), "2027-03-30")
            .iter()
            .any(|f| f.id == "checklist")
    );
}

/// `paperwork presence` and `citizenship answers` must count the same days and find the same
/// sign day, for many made-up histories (leap days, temporary status, trips around PR).
#[test]
fn paperwork_and_citizenship_count_the_same_days() {
    use paperbeaver::paperwork::facts;
    use paperbeaver::paperwork::store::{self, Period, ProcessState, Trip};
    let p = facts::citizenship();
    let base = NaiveDate::from_ymd_opt(2019, 2, 26).unwrap();
    let day = |n: u64| (base + chrono::Days::new(n)).format("%Y-%m-%d").to_string();
    let mut seed = 7u64;
    let mut rnd = |below: u64| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (seed >> 33) % below
    };
    let (mut met, mut short) = (0, 0);
    for round in 0..300 {
        let pr = day(rnd(1500));
        let sign = day(1200 + rnd(2000));
        let today = day(1200 + rnd(2000));
        let trips: Vec<(String, String)> = (0..rnd(12))
            .map(|_| {
                let left = rnd(3200);
                (day(left), day(left + rnd(120)))
            })
            .collect();
        let temps: Vec<(String, String)> = (0..rnd(3))
            .map(|_| {
                let from = rnd(1500);
                (day(from), day(from + rnd(900)))
            })
            .collect();
        let mut ps = ProcessState::default();
        ps.fields.insert("pr_date".into(), pr.clone());
        ps.trips = trips
            .iter()
            .map(|(left, returned)| Trip {
                left: left.clone(),
                returned: returned.clone(),
                where_: None,
            })
            .collect();
        ps.temp_periods = temps
            .iter()
            .map(|(from, to)| Period {
                from: from.clone(),
                to: to.clone(),
            })
            .collect();
        let now = NaiveDate::parse_from_str(&today, "%Y-%m-%d").unwrap();
        let tracker = store::presence(&p, &ps, Some(&sign), now).unwrap().unwrap();
        let guided = presence(&pr, &sign, &trips, &temps, &today).unwrap();
        assert_eq!(
            (
                guided.total,
                guided.needed,
                guided.met,
                guided.short_by,
                guided.earliest
            ),
            (
                tracker.total,
                tracker.needed,
                tracker.met,
                tracker.short_by,
                tracker.earliest
            ),
            "round {round}: pr {pr} sign {sign} today {today}"
        );
        if tracker.met {
            met += 1;
        } else {
            short += 1;
        }
    }
    assert!(
        met > 20 && short > 20,
        "the sweep is one-sided: {met}/{short}"
    );
}

// ---- review of the nomads reader ----

/// Collects a nomads CSV into a fresh draft with a PR date, then asks `answers`.
fn collect_nomads(tag: &str, csv: &str) -> (PathBuf, String) {
    let u = user(tag);
    let toml = env().join(format!("{tag}.toml"));
    std::fs::write(
        &toml,
        "pr_date = \"2021-06-01\"\nsign_date = \"2026-11-08\"\n",
    )
    .unwrap();
    run(&u, &["put", toml.to_str().unwrap()]).unwrap();
    let f = env().join(format!("{tag}-nomads.csv"));
    std::fs::write(&f, csv).unwrap();
    let _ = run(&u, &["collect", "nomads", f.to_str().unwrap()]);
    let (out, _) = run(&u, &["answers", D::answers_file(&u).to_str().unwrap()]).unwrap();
    (u, out)
}

#[test]
fn a_nomads_row_that_is_not_read_is_named_and_blocks_ready() {
    let head = "Arrival date,Departure date,City,Country\n2022-01-01,2022-06-20,Paris,France\n";
    for (tag, row) in [
        ("open", "2026-05-15,,Cancun,Mexico"),
        ("present", "2026-05-15,present,Cancun,Mexico"),
        ("month", "2026-05-15,2026-11,Cancun,Mexico"),
        ("nowhere", "2026-05-15,2026-06-15,Cancun,"),
        ("backwards", "2026-05-15,2026-05-01,Cancun,Mexico"),
        ("slashes", "01/03/2024,02/04/2024,Cancun,Mexico"),
    ] {
        let (u, out) = collect_nomads(tag, &format!("{head}{row}\n"));
        let named = out
            .lines()
            .any(|l| l.starts_with("FAIL trips") && l.contains("row 3"));
        assert!(named && out.contains("ready: no"), "{tag}: {out}");
        // The owner checks and puts the trips: the row is resolved.
        let toml = env().join(format!("{tag}-fix.toml"));
        std::fs::write(&toml, "trips = []\n").unwrap();
        run(&u, &["put", toml.to_str().unwrap()]).unwrap();
        let (out, _) = run(&u, &["answers", D::answers_file(&u).to_str().unwrap()]).unwrap();
        // Answered, so it no longer blocks, but it is still named.
        assert!(!trip_fails(&out).contains("row 3"), "{tag}: {out}");
        let warned = lines(&out, "WARN trips").join("\n");
        assert!(warned.contains("row 3"), "{tag}: {out}");
    }
    // A later file that reads the row's start day clears it. One without the row does not.
    let (u, _) = collect_nomads("later", &format!("{head}2026-05-15,,Cancun,Mexico\n"));
    let out = recollect(&u, "later", head);
    assert!(trip_fails(&out).contains("row 3"), "{out}");
    let out = recollect(
        &u,
        "later",
        &format!("{head}2026-05-15,2026-06-15,Cancun,Mexico\n"),
    );
    assert!(!out.contains("row 3"), "{out}");
}

fn stay(from: &str, to: &str, country: &str) -> C::Stay {
    C::Stay {
        from: from.into(),
        to: to.into(),
        city: None,
        country: country.into(),
    }
}

#[test]
fn a_short_gap_does_not_break_a_police_stay() {
    let trips = C::trips_from_stays(&[
        stay("2025-01-01", "2025-04-10", "Mexico"),
        stay("2025-04-12", "2025-07-20", "Mexico"),
    ]);
    let mut a = base();
    a.insert("trips".into(), Value::Array(trips));
    a.insert("sign_date".into(), json!("2026-11-08"));
    let need = A::police_countries(&a).need;
    assert!(need.iter().any(|(c, _)| c == "Mexico"), "{need:?}");
}

#[test]
fn a_listed_day_in_canada_is_never_joined_away() {
    for day in ["2025-02-10", "2025-02-11", "2025-02-12"] {
        let t = C::trips_from_stays(&[
            stay("2025-02-01", "2025-02-10", "Mexico"),
            stay(day, day, "Canada"),
            stay("2025-02-12", "2025-02-20", "Australia"),
        ]);
        assert_eq!(t.len(), 2, "{day}: {t:?}");
    }
}

#[test]
fn the_gap_warning_names_the_joins_that_were_made() {
    let warning = |stays: &[C::Stay]| {
        let mut a = base();
        a.insert("trips".into(), Value::Array(C::trips_from_stays(stays)));
        a.insert("_sources".into(), json!({"trips": "nomads"}));
        A::judge_answers(&a, TODAY)
            .into_iter()
            .find(|f| f.id == "trips" && f.level == "WARN")
            .unwrap()
            .msg
    };
    // Madrid lies inside Lisbon; the join to Tokyo is across a 2-day gap.
    let missed = warning(&[
        stay("2025-01-01", "2025-01-20", "Portugal"),
        stay("2025-01-05", "2025-01-10", "Spain"),
        stay("2025-01-22", "2025-01-30", "Japan"),
    ]);
    assert!(
        missed.contains("2-day gap") && missed.contains("2025-01-01"),
        "{missed}"
    );
    // Both short stays lie inside Lisbon: no gap was joined.
    let none = warning(&[
        stay("2025-01-01", "2025-01-30", "Portugal"),
        stay("2025-01-05", "2025-01-10", "Spain"),
        stay("2025-01-12", "2025-01-14", "France"),
    ]);
    assert!(!none.contains("2-day gap"), "{none}");
}

#[test]
fn nomads_temporary_days_are_warned_like_trips() {
    let mut a = base();
    a.insert(
        "temp_periods".into(),
        json!([{"from": "2020-01-01", "to": "2020-02-01", "status": "visitor"}]),
    );
    a.insert("_sources".into(), json!({"temp_periods": "nomads"}));
    let f = A::judge_answers(&a, TODAY);
    assert!(
        f.iter()
            .any(|f| f.id == "temp_periods" && f.level == "WARN"),
        "{f:?}"
    );
}

/// The draft count for rows written as day pairs, through the one function every caller uses.
fn presence(
    pr: &str,
    sign: &str,
    trips: &[(String, String)],
    temps: &[(String, String)],
    today: &str,
) -> Option<A::Presence> {
    let mut a = A::Answers::new();
    a.insert("pr_date".into(), json!(pr));
    let rows = |v: &[(String, String)], from: &str, to: &str| {
        v.iter()
            .map(|(f, t)| json!({ from: f, to: t }))
            .collect::<Vec<_>>()
    };
    a.insert("trips".into(), json!(rows(trips, "left", "returned")));
    a.insert("temp_periods".into(), json!(rows(temps, "from", "to")));
    A::count(&a, sign, today)
}

/// Hand-counted cases of the CIT 0407 rules, so the counter is not only compared with itself.
#[test]
fn the_counter_matches_hand_counted_cases() {
    let pair = |a: &str, b: &str| vec![(a.to_string(), b.to_string())];
    let total = |trips: &[(String, String)], temps: &[(String, String)]| {
        presence("2021-01-01", "2024-01-01", trips, temps, "2024-01-01")
            .unwrap()
            .total
    };
    assert_eq!(total(&[], &[]), 1095); // three full years, the sign day not counted
    // Left 1 March, back 11 March: the 9 days between are away.
    assert_eq!(total(&pair("2022-03-01", "2022-03-11"), &[]), 1086);
    // 100 days as a visitor before PR count half.
    assert_eq!(total(&[], &pair("2020-01-01", "2020-04-09")), 1145);
    // 731 days before PR are capped at 365.
    assert_eq!(total(&[], &pair("2019-01-01", "2020-12-31")), 1460);
}

/// Random rows: every row that is not read is named, and no listed day in Canada falls
/// inside a trip.
#[test]
fn random_rows_never_vanish_and_canada_days_stay_counted() {
    let base_day = NaiveDate::from_ymd_opt(2022, 1, 1).unwrap();
    let day = |n: u64| {
        (base_day + chrono::Days::new(n))
            .format("%Y-%m-%d")
            .to_string()
    };
    let mut seed = 11u64;
    let mut rnd = |below: u64| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (seed >> 33) % below
    };
    for round in 0..80 {
        let dirty = round % 2 == 1;
        let (mut csv, mut bad, mut canada) =
            (String::from("start,end,city,country\n"), vec![], vec![]);
        let mut at = 0;
        for row in 2..(4 + rnd(10)) {
            at += rnd(4);
            let (from, len) = (at, if rnd(3) == 0 { 0 } else { rnd(20) });
            at += len;
            let country = ["Canada", "Mexico", "Japan"][rnd(3) as usize];
            let good = (day(from), day(at), country.to_string());
            let (a, b, c) = if dirty && rnd(5) == 0 {
                let (a, b, c) = good;
                let kind = rnd(5);
                // A stay in Canada with a full start day warns; everything else blocks.
                let soft = c == "Canada" && matches!(kind, 0 | 1 | 4);
                bad.push((row, if soft { "WARN trips" } else { "FAIL trips" }));
                if soft {
                    let start = day(from + u64::from(kind == 4));
                    canada.push((start.clone(), start));
                }
                match kind {
                    0 => (a, String::new(), c),
                    1 => (a, "present".into(), c),
                    2 => (String::new(), b, c),
                    3 => (a, b, String::new()),
                    _ => (day(from + 1), day(from), c),
                }
            } else {
                if country == "Canada" {
                    canada.push((day(from), day(at)));
                }
                good
            };
            csv.push_str(&format!("{a},{b},City,{c}\n"));
        }
        let (u, out) = collect_nomads(&format!("random{round}"), &csv);
        for (row, level) in &bad {
            let named = out.lines().any(|l| {
                l.starts_with(level)
                    && (l.contains(&format!("row {row} ")) || l.contains(&format!("row {row};")))
            });
            assert!(named, "round {round}: row {row} vanished\n{csv}\n{out}");
        }
        if bad.iter().any(|(_, level)| *level == "FAIL trips") {
            continue;
        }
        let a = D::read_answers(&D::answers_file(&u)).unwrap();
        for t in a
            .get("trips")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let (left, back) = (t["left"].as_str().unwrap(), t["returned"].as_str().unwrap());
            for (from, to) in &canada {
                // A trip's inner days are away: no Canada day may be one of them.
                assert!(
                    from.as_str() >= back || to.as_str() <= left,
                    "round {round}: Canada {from}..{to} inside {left}..{back}\n{csv}"
                );
            }
        }
    }
}

// ---- second review of the nomads reader ----

fn recollect(u: &Path, tag: &str, csv: &str) -> String {
    let f = env().join(format!("{tag}-nomads.csv"));
    std::fs::write(&f, csv).unwrap();
    let _ = run(u, &["collect", "nomads", f.to_str().unwrap()]);
    run(u, &["answers", D::answers_file(u).to_str().unwrap()])
        .unwrap()
        .0
}

fn lines<'a>(out: &'a str, start: &str) -> Vec<&'a str> {
    out.lines().filter(|l| l.starts_with(start)).collect()
}

const FOUR: &str = "start,end,city,country\n2022-01-01,2022-06-20,Paris,France\n2022-06-20,2022-12-10,Madrid,Spain\n2022-12-10,2023-05-30,Porto,Portugal\n2023-05-30,2023-08-30,Rome,Italy\n";

#[test]
fn a_collect_that_drops_saved_trips_names_them_and_blocks() {
    let open = format!("{FOUR}2026-05-15,,Cancun,Mexico\n");
    let (u, out) = collect_nomads("dropped", &open);
    let fail = lines(&out, "FAIL trips").join("\n");
    assert!(
        fail.contains("whole file") && fail.contains("sign day"),
        "{out}"
    );
    let only = "start,end,city,country\n2026-05-15,2026-06-15,Cancun,Mexico\n";
    // Twice: the second run must not forget what the first one dropped.
    for _ in 0..2 {
        let out = recollect(&u, "dropped", only);
        let fail = lines(&out, "FAIL trips").join("\n");
        assert!(fail.contains("2022-01-01 to 2023-08-30"), "{out}");
    }
    let whole = format!("{FOUR}2026-05-15,2026-06-15,Cancun,Mexico\n");
    let out = recollect(&u, "dropped", &whole);
    assert!(lines(&out, "FAIL trips").is_empty(), "{out}");
    // A put confirms too.
    recollect(&u, "dropped", only);
    let toml = env().join("dropped-put.toml");
    std::fs::write(&toml, "trips = []\n").unwrap();
    run(&u, &["put", toml.to_str().unwrap()]).unwrap();
    let out = recollect(&u, "dropped", only);
    assert!(lines(&out, "FAIL trips").is_empty(), "{out}");
}

#[test]
fn harmless_unread_rows_warn_and_do_not_block() {
    let head = "start,end,city,country\n2025-02-01,2025-02-10,Cancun,Mexico\n";
    // A stay in Canada that is still open: its start day still splits the trips around it.
    for (tag, end) in [("home", ""), ("home-now", "present")] {
        let csv =
            format!("{head}2025-02-11,{end},Toronto,Canada\n2025-02-12,2025-02-20,Tokyo,Japan\n");
        let (u, out) = collect_nomads(tag, &csv);
        assert!(lines(&out, "FAIL trips").is_empty(), "{out}");
        assert!(
            lines(&out, "WARN trips").join("\n").contains("row 3"),
            "{out}"
        );
        let a = D::read_answers(&D::answers_file(&u)).unwrap();
        assert_eq!(a["trips"].as_array().unwrap().len(), 2, "{tag}");
    }
    // Without a full start day it is unclear, so it blocks.
    let (_, out) = collect_nomads("home-nostart", &format!("{head},,Toronto,Canada\n"));
    assert!(!lines(&out, "FAIL trips").is_empty(), "{out}");
    // The owner's trips are kept whatever the row says.
    let open = format!("{head}2025-06-01,,Tokyo,Japan\n");
    let (u, _) = collect_nomads("owned", &open);
    let toml = env().join("owned-put.toml");
    std::fs::write(&toml, "trips = []\n").unwrap();
    run(&u, &["put", toml.to_str().unwrap()]).unwrap();
    let out = recollect(&u, "owned", &open);
    assert!(lines(&out, "FAIL trips").is_empty(), "{out}");
    assert!(
        lines(&out, "WARN trips").join("\n").contains("row 3"),
        "{out}"
    );
}

#[test]
fn a_stray_quote_that_swallows_rows_blocks() {
    let csv = "start,end,city,country\n2025-02-01,2025-02-10,\"Cancun,Mexico\n2025-03-01,2025-09-20,\"Rome,Italy\n";
    let (_, out) = collect_nomads("quote", csv);
    let fail = lines(&out, "FAIL trips").join("\n");
    assert!(fail.contains("quotes are broken"), "{out}");
}

// ---- third review: nothing shown is forgotten ----

fn put_trips(u: &Path, tag: &str, trips: &[(&str, &str)], today: &str) {
    let mut text = String::new();
    for (left, back) in trips {
        text.push_str(&format!(
            "[[trips]]\nleft = \"{left}\"\nreturned = \"{back}\"\ncountry = \"France\"\n"
        ));
    }
    if trips.is_empty() {
        text = "trips = []\n".into();
    }
    let toml = env().join(format!("{tag}-put.toml"));
    std::fs::write(&toml, text).unwrap();
    run(u, &["put", toml.to_str().unwrap(), "--today", today]).unwrap();
}

fn trip_fails(out: &str) -> String {
    lines(out, "FAIL trips").join("\n")
}

fn answers_of(u: &Path) -> String {
    run(u, &["answers", D::answers_file(u).to_str().unwrap()])
        .unwrap()
        .0
}

#[test]
fn a_row_not_read_stays_until_its_own_start_day_is_read() {
    let head = "start,end,city,country\n";
    let old = "2021-06-01,2026-02-01,Toronto,Canada\n";
    let (u, _) = collect_nomads("keep", &format!("{head}{old}2026-02-01,,Cancun,Mexico\n"));
    let named = |out: &str| {
        assert!(trip_fails(out).contains("keep-nomads.csv row 3"), "{out}");
        assert!(out.contains("ready: no"), "{out}");
    };
    // Another file, then the same file with the row deleted.
    let f = env().join("keep-2024-nomads.csv");
    std::fs::write(&f, format!("{head}2024-02-01,2024-02-10,Oslo,Norway\n")).unwrap();
    run(&u, &["collect", "nomads", f.to_str().unwrap()]).unwrap();
    named(&answers_of(&u));
    named(&recollect(&u, "keep", &format!("{head}{old}")));
    // A failed collect with another bad row keeps the older one.
    let f = env().join("keep-fail-nomads.csv");
    std::fs::write(&f, format!("{head}2025-03-01,,Lima,Peru\n")).unwrap();
    run(&u, &["collect", "nomads", f.to_str().unwrap()]).unwrap_err();
    let out = answers_of(&u);
    named(&out);
    assert!(
        trip_fails(&out).contains("keep-fail-nomads.csv row 2"),
        "{out}"
    );
    // The whole file with both end days clears both.
    let whole = format!(
        "{head}{old}2024-02-01,2024-02-10,Oslo,Norway\n2025-03-01,2025-03-09,Lima,Peru\n2026-02-01,2026-11-01,Cancun,Mexico\n"
    );
    let out = recollect(&u, "keep", &whole);
    assert!(trip_fails(&out).is_empty(), "{out}");
}

#[test]
fn a_trip_the_owners_trips_do_not_cover_blocks_until_the_next_put() {
    let head = "start,end,city,country\n2022-01-01,2022-06-20,Paris,France\n";
    let (u, _) = collect_nomads("own", head);
    put_trips(&u, "own", &[("2022-01-01", "2022-06-20")], TODAY);
    // No shared day.
    let peru = format!("{head}2026-09-01,2026-10-20,Lima,Peru\n");
    let out = recollect(&u, "own", &peru);
    let fail = trip_fails(&out);
    assert!(fail.contains("2026-09-01 to 2026-10-20 (Peru)"), "{out}");
    assert!(out.contains("ready: no"), "{out}");
    // The whole file cannot change trips the owner put: the advice must not say so.
    assert!(
        !fail.contains("`collect nomads` with the whole file"),
        "{out}"
    );
    // A put after it was shown settles it, and a repeat does not block again.
    put_trips(
        &u,
        "own",
        &[("2022-01-01", "2022-06-20"), ("2026-09-01", "2026-10-02")],
        TODAY,
    );
    let out = recollect(&u, "own", &peru);
    assert!(trip_fails(&out).is_empty(), "{out}");
    // Shared days, but longer than anything shown before the put.
    let longer = format!("{head}2026-09-01,2026-10-30,Lima,Peru\n");
    let out = recollect(&u, "own", &longer);
    assert!(
        trip_fails(&out).contains("2026-09-01 to 2026-10-30"),
        "{out}"
    );
}

#[test]
fn a_new_row_that_looks_like_an_answered_one_blocks_again() {
    let head = "start,end,city,country\n2022-01-01,2022-06-20,Paris,France\n";
    let one = format!("{head},,Lima,Peru\n");
    let (u, _) = collect_nomads("alike", &one);
    put_trips(&u, "alike", &[("2022-01-01", "2022-06-20")], TODAY);
    assert!(trip_fails(&recollect(&u, "alike", &one)).is_empty());
    // A second trip with no day yet reads the same as the answered one.
    let out = recollect(&u, "alike", &format!("{one},,Lima,Peru\n"));
    assert!(trip_fails(&out).contains("row 4"), "{out}");
}

#[test]
fn an_early_return_from_a_planned_end_needs_no_put() {
    let head = "start,end,city,country\n2022-01-01,2022-06-20,Paris,France\n";
    let plan = format!("{head}2026-08-01,2026-12-31,Cancun,Mexico\n");
    let back = format!("{head}2026-08-01,2026-08-20,Cancun,Mexico\n");
    let (u, out) = collect_nomads("early", &plan);
    assert!(
        lines(&out, "WARN trips")
            .join("\n")
            .contains("ends after today"),
        "{out}"
    );
    let out = recollect(&u, "early", &back);
    assert!(trip_fails(&out).is_empty(), "{out}");
    let peru = format!("{back}2026-09-01,2026-10-20,Lima,Peru\n");
    recollect(&u, "early", &peru);
    let a = D::read_answers(&D::answers_file(&u)).unwrap();
    assert_eq!(a["trips"].as_array().unwrap().len(), 3);
    // An end that was already past when collected gets shorter: still a loss.
    let shorter = format!("{back}2026-09-01,2026-10-10,Lima,Peru\n");
    let out = recollect(&u, "early", &shorter);
    assert!(
        trip_fails(&out).contains("2026-09-01 to 2026-10-20"),
        "{out}"
    );
}

#[test]
fn a_collect_over_the_owners_trips_says_they_were_kept() {
    let csv = "start,end,city,country\n2022-01-01,2022-06-20,Paris,France\n";
    let (u, _) = collect_nomads("kept", csv);
    put_trips(&u, "kept", &[("2022-01-02", "2022-06-19")], TODAY);
    let f = env().join("kept-nomads.csv");
    let (out, _) = run(&u, &["collect", "nomads", f.to_str().unwrap()]).unwrap();
    assert!(out.contains("kept yours: trips"), "{out}");
}

type Days = (String, String);

/// `n` days after a day.
fn after(d: &str, n: i64) -> String {
    (day(d) + chrono::Duration::days(n))
        .format("%Y-%m-%d")
        .to_string()
}

/// Days in the 5 years before the 2026-12-31 sign day, less the full days away on the
/// shown trips. It knows only the true history. A day two trips share is a day present.
fn true_count(shown: &[bool], trips: &[Days]) -> i64 {
    day("2021-12-31")
        .iter_days()
        .take_while(|d| *d < day("2026-12-31"))
        .map(|d| d.format("%Y-%m-%d").to_string())
        .filter(|d| {
            !trips
                .iter()
                .zip(shown)
                .any(|((left, back), s)| *s && left < d && d < back)
        })
        .count() as i64
}

// Row kinds: the true trip; no end day; no day at all; a planned end; days swapped; no
// country; and a one-day stay beside the trip on its start day, abroad or in Canada.
const TRUE: u64 = 0;
const OPEN: u64 = 1;
const DAYLESS: u64 = 2;
const PLANNED: u64 = 3;
const SWAPPED: u64 = 4;
const NOCOUNTRY: u64 = 5;
const NEAR_ABROAD: u64 = 6;
const NEAR_CANADA: u64 = 7;
// The true trip written as stays that share their border days; and a stay from before the
// 5-year window, which no put lists.
const LEGS: u64 = 8;
const OLD: u64 = 9;
// An older export: the trip with an end that is too early.
const SHORT: u64 = 10;
// The true days, or the trip's legs, in another country than before.
const MOVED: u64 = 11;
const MOVED_LEGS: u64 = 12;

/// What the nomads files showed about the draft in hand, computed from the rows alone.
#[derive(Clone, Default)]
struct Known {
    /// The last day a readable row of the trip was seen to reach: the full days away
    /// before it must stay counted or named. Empty: no readable row yet.
    read: Vec<String>,
    /// Kinds of unread rows collected for the trip, as bits.
    rows: Vec<u64>,
    /// A file gave the whole trip after its return day.
    done: Vec<bool>,
}

impl Known {
    fn new(n: usize) -> Known {
        Known {
            read: vec![String::new(); n],
            rows: vec![0; n],
            done: vec![false; n],
        }
    }
    fn add(&mut self, other: &Known) {
        for i in 0..self.read.len() {
            self.read[i] = self.read[i].clone().max(other.read[i].clone());
            self.rows[i] |= other.rows[i];
            self.done[i] |= other.done[i];
        }
    }
}

/// The invariant, by day: what `answers` calls ready either counts a passed day of a shown
/// trip (a border day at each end may differ) or names it, also when no file showed it
/// after that day. No excuse for a day of a shown trip. An unread row is named until a saved
/// trip covers the days it gave: each row by its own days, so one named row excuses no
/// other. `older`: rows whose days an older version dropped. None when `answers` is not
/// ready.
fn lost(u: &Path, k: &Known, older: &[u64], trips: &[Days], today: &str) -> Option<Vec<String>> {
    let a = D::read_answers(&D::answers_file(u)).unwrap();
    let found = A::judge_answers(&a, today);
    if found.iter().any(|f| f.id == "trips" && f.level == "FAIL") {
        return None;
    }
    let warned: String = found
        .iter()
        .filter(|f| f.id == "trips" && f.msg.contains("your `put`"))
        .map(|f| f.msg.clone() + "\n")
        .collect();
    let range = regex::Regex::new(r"(\d{4}-\d\d-\d\d) to (\d{4}-\d\d-\d\d)").unwrap();
    let mut named: Vec<Days> = range
        .captures_iter(&warned)
        .map(|c| (c[1].to_string(), c[2].to_string()))
        .collect();
    // The warning about shared days lists single days, before its first `;` after them.
    let one = regex::Regex::new(r"\d{4}-\d\d-\d\d").unwrap();
    for f in found
        .iter()
        .filter(|f| f.msg.starts_with("two saved trips share"))
    {
        let list = f.msg.split(';').next().unwrap_or("");
        named.extend(
            one.find_iter(list)
                .map(|d| (d.as_str().to_string(), d.as_str().to_string())),
        );
    }
    let saved: Vec<Days> = a
        .get("trips")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|t| Some((t["left"].as_str()?.into(), t["returned"].as_str()?.into())))
        .collect();
    let within =
        |set: &[Days], d: &str| set.iter().any(|(a, b)| a.as_str() <= d && d <= b.as_str());
    // A day that is only the shared border of two saved trips is not covered: it is lost
    // unless it is named.
    let border = |d: &str| {
        saved.iter().any(|(_, back)| back == d)
            && saved.iter().any(|(left, _)| left == d)
            && !saved.iter().any(|(a, b)| a.as_str() < d && d < b.as_str())
    };
    let mut out = vec![];
    for (i, (left, back)) in trips.iter().enumerate() {
        if !k.read[i].is_empty() {
            let mut d = after(left, 1);
            while d < *back && *d < *today {
                if (!within(&saved, &d) || border(&d)) && !within(&named, &d) {
                    out.push(format!("day {d}"));
                    break;
                }
                d = after(&d, 1);
            }
            continue;
        }
        for kind in [OPEN, DAYLESS, SWAPPED, NOCOUNTRY] {
            if k.rows[i] & (1 << kind) == 0 {
                continue;
            }
            let answered = saved.iter().any(|(l, r)| match kind {
                OPEN => l <= left && r > left,
                DAYLESS => false,
                _ => l <= left && r >= back,
            });
            let named = match kind {
                OPEN => warned.contains(&format!("[{left}]")),
                DAYLESS => warned.contains("it gave no day"),
                SWAPPED => warned.contains(&format!("[{back} to {left}]")),
                _ => warned.contains(&format!("[{left} to {back}]")),
            };
            let old = older[i] & (1 << kind) != 0 && warned.contains("an older version");
            if !answered && !named && !old {
                out.push(format!("row {kind} of {left}"));
            }
        }
    }
    Some(out)
}

/// A trip a file last put in France, that saved trips cover without naming it, while
/// `answers` neither blocks nor names France for it.
fn unnamed_country(u: &Path, moved: &[bool], trips: &[Days], today: &str) -> Option<usize> {
    let a = D::read_answers(&D::answers_file(u)).unwrap();
    let found = A::judge_answers(&a, today);
    if found.iter().any(|f| f.id == "trips" && f.level == "FAIL") {
        return None;
    }
    let saved: Vec<&Value> = a.get("trips").and_then(Value::as_array)?.iter().collect();
    let range = regex::Regex::new(r"(\d{4}-\d\d-\d\d) to (\d{4}-\d\d-\d\d) \([^)]*France").unwrap();
    (0..trips.len()).find(|&i| {
        let (left, back) = &trips[i];
        let over: Vec<&&Value> = saved
            .iter()
            .filter(|t| {
                t["left"].as_str().is_some_and(|l| l < back.as_str())
                    && t["returned"].as_str().is_some_and(|r| r > left.as_str())
            })
            .collect();
        moved[i]
            && after(left, 1).as_str() < today
            && !over.is_empty()
            && !over
                .iter()
                .any(|t| t["country"].as_str().is_some_and(|c| c.contains("France")))
            && !found.iter().any(|f| {
                range
                    .captures_iter(&f.msg)
                    .any(|c| c[1] < **back && c[2] > **left)
            })
    })
}

/// Collects one file, or several with `collect-all`.
fn collect_files(
    u: &Path,
    dir: &Path,
    trips: &[Days],
    files: &[Vec<(usize, u64)>],
    name: &str,
    today: &str,
) {
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).unwrap();
    for (k, rows) in files.iter().enumerate() {
        let mut text = String::from("start,end,city,country\n");
        for (i, kind) in rows {
            let (left, back) = &trips[*i];
            text.push_str(&match *kind {
                OPEN => format!("{left},,City,Mexico\n"),
                DAYLESS => format!(
                    "{},{},City,Mexico\n",
                    day(left).format("%d/%m/%Y"),
                    day(back).format("%d/%m/%Y")
                ),
                PLANNED => format!("{left},2026-12-31,City,Mexico\n"),
                SWAPPED => format!("{back},{left},City,Mexico\n"),
                NOCOUNTRY => format!("{left},{back},City,\n"),
                NEAR_ABROAD => format!("{left},{left},Near,Mexico\n"),
                NEAR_CANADA => format!("{left},{left},Toronto,Canada\n"),
                LEGS => legs(&trips[*i])
                    .iter()
                    .map(|(a, b)| format!("{a},{b},City,Mexico\n"))
                    .collect(),
                OLD => "2019-03-01,2019-03-20,City,Mexico\n".into(),
                MOVED => format!("{left},{back},City,France\n"),
                MOVED_LEGS => legs(&trips[*i])
                    .iter()
                    .map(|(a, b)| format!("{a},{b},City,France\n"))
                    .collect(),
                SHORT => {
                    let half = (day(back) - day(left)).num_days() / 2;
                    format!("{left},{},City,Mexico\n", after(left, half))
                }
                _ => format!("{left},{back},City,Mexico\n"),
            });
        }
        std::fs::write(dir.join(format!("{k}-{name}nomads.csv")), text).unwrap();
    }
    let one = dir.join(format!("0-{name}nomads.csv"));
    let _ = match files.len() {
        1 => run(
            u,
            &["collect", "nomads", one.to_str().unwrap(), "--today", today],
        ),
        _ => run(u, &["collect-all", dir.to_str().unwrap(), "--today", today]),
    };
}

/// The stays of one trip, made from its days: a one-night stop early on when it is long
/// enough, and a cut in the middle.
fn legs((left, back): &Days) -> Vec<Days> {
    let n = (day(back) - day(left)).num_days();
    let mut cuts = vec![left.clone()];
    if n >= 6 {
        cuts.extend([after(left, 2), after(left, 3), after(left, n / 2 + 2)]);
    } else if n >= 2 {
        cuts.push(after(left, 1));
    }
    cuts.push(back.clone());
    cuts.dedup();
    cuts.windows(2)
        .map(|w| (w[0].clone(), w[1].clone()))
        .collect()
}

fn put_country(u: &Path, tag: &str, trips: &[Days], country: &str, today: &str) {
    let mut text = String::new();
    for (left, back) in trips {
        text.push_str(&format!(
            "[[trips]]\nleft = \"{left}\"\nreturned = \"{back}\"\ncountry = \"{country}\"\n"
        ));
    }
    if trips.is_empty() {
        text = "trips = []\n".into();
    }
    let toml = env().join(format!("{tag}-put.toml"));
    std::fs::write(&toml, text).unwrap();
    run(u, &["put", toml.to_str().unwrap(), "--today", today]).unwrap();
}

/// Rewrites the draft the way the version before this one saved it: no reader key or
/// record of stays read, answered stays as two days, answered rows as their ids.
fn as_older_version(u: &Path) {
    let file = D::answers_file(u);
    let mut a = D::read_answers(&file).unwrap();
    for k in ["_reader", "_seen", "_put_day"] {
        a.remove(k);
    }
    let each = |a: &mut A::Answers, k: &str, f: &dyn Fn(&Value) -> Value| {
        if let Some(Value::Array(v)) = a.get_mut(k) {
            v.iter_mut().for_each(|x| *x = f(x));
        }
    };
    let without_city = |x: &Value| {
        let mut x = x.clone();
        x.as_object_mut().map(|o| o.remove("city"));
        x
    };
    each(&mut a, "_shown", &without_city);
    each(&mut a, "_unread", &without_city);
    each(
        &mut a,
        "_settled",
        &|s| serde_json::json!({"from": s["from"], "to": s["to"]}),
    );
    each(&mut a, "_settled_rows", &|r| {
        r.get("id").unwrap_or(r).clone()
    });
    D::write_answers(&file, &a).unwrap();
}

/// The hand-made history behind the rule above for a lost draft (seeds 482 and 813): the
/// restored version never saw the unread row, the newest one did, so the row stays open.
#[test]
fn restore_with_no_draft_keeps_the_unread_rows_of_the_newest_version() {
    let u = user("lost-draft-rows");
    let dir = env().join("lost-draft-rows-files");
    std::fs::create_dir_all(&dir).unwrap();
    let file = D::answers_file(&u);
    let put = |name: &str, text: &str| {
        let p = dir.join(name);
        std::fs::write(&p, text).unwrap();
        run(&u, &["put", p.to_str().unwrap()]).unwrap();
    };
    put("head.toml", "pr_date = \"2021-06-01\"\n");
    put("head.toml", "pr_date = \"2021-06-02\"\n");
    let before_the_row = D::list_versions(&file)[0].clone();
    let csv = dir.join("nomads.csv");
    std::fs::write(
        &csv,
        "start,end,city,country\n2023-01-01,2023-01-10,City,Mexico\n2023-03-01,,City,Mexico\n",
    )
    .unwrap();
    run(
        &u,
        &[
            "collect",
            "nomads",
            csv.to_str().unwrap(),
            "--today",
            "2026-06-01",
        ],
    )
    .unwrap();
    put("head.toml", "pr_date = \"2021-06-03\"\n"); // keeps a version that has the row
    std::fs::remove_file(&file).unwrap();
    let (said, _) = run(&u, &["restore", &before_the_row, "--today", "2026-06-02"]).unwrap();
    assert!(said.contains("comes from the kept versions"), "{said}");
    let a = D::read_answers(&file).unwrap();
    let unread = a
        .get("_unread")
        .map(ToString::to_string)
        .unwrap_or_default();
    assert!(unread.contains("no full end date"), "{unread}");
}

/// Made-up true histories, then random orders of collect (whole file, part file, a second
/// tracker, bad row, swapped days, no country, planned end, a stay beside a trip, failed
/// file), collect-all, put (whole, partial, shortened), restore over a whole, missing,
/// restarted or damaged draft, a draft saved by the older version, and repeat, while the
/// clock moves. Trips may share a border day, or be written as stays that do. Never ready
/// with a shown day lost in silence; and the whole correct file, or a correct put, is ready
/// again with no warning about a `put` except the kinds `SKILL.md` names, so blocking or
/// warning on everything does not pass.
///
/// A failure prints its seed: run it alone with `PAPERBEAVER_SEED=<seed>`.
/// `PAPERBEAVER_SEQUENCES=1000` runs more. `PAPERBEAVER_MOVES=lost,main` turns on only
/// those of the extra moves `border`, `shorten`, `second`, `lost`, `main`, `legs` (stays
/// that touch, and free-form puts over them), `cut` (a planned trip cut short), `old` (a
/// stay before the window), `names` (a put that names two countries) and `later` (time
/// passes with no new collect).
#[test]
fn no_order_of_collects_puts_and_restores_reads_more_days_than_the_truth() {
    let env_u64 = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<u64>().ok());
    let seeds: Vec<u64> = match env_u64("PAPERBEAVER_SEED") {
        Some(s) => vec![s],
        None => (0..env_u64("PAPERBEAVER_SEQUENCES").unwrap_or(150)).collect(),
    };
    let moves = std::env::var("PAPERBEAVER_MOVES").unwrap_or_else(|_| {
        "border,shorten,second,lost,main,legs,cut,old,names,later,short,country".into()
    });
    let on = |m: &str| moves.split(',').any(|x| x == m);
    let mut bad: Vec<String> = vec![];
    let range = regex::Regex::new(r"(\d{4}-\d\d-\d\d) to (\d{4}-\d\d-\d\d)").unwrap();
    for &round in &seeds {
        let mut seed = round.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 5;
        let mut rnd = move |below: u64| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            (seed >> 33) % below
        };
        let mut at = "2022-01-01".to_string();
        let trips: Vec<Days> = (0..2 + rnd(4))
            .map(|i| {
                // The leave day of one stay is often the arrival day of the next.
                let gap = if i > 0 && on("border") && rnd(3) == 0 {
                    0
                } else {
                    5 + rnd(200) as i64
                };
                let left = after(&at, gap);
                at = after(&left, 3 + rnd(90) as i64);
                (left, at.clone())
            })
            .collect();
        let mut trips = trips;
        // Still away when the first files are read.
        if on("cut") && rnd(2) == 0 {
            let left = after("2026-05-01", rnd(60) as i64);
            let back = after(&left, 20 + rnd(150) as i64);
            *trips.last_mut().unwrap() = (left, back);
        }
        let n = trips.len();
        // How the tracker writes each trip.
        let written: Vec<u64> = (0..n)
            .map(|_| {
                if on("legs") && rnd(2) == 0 {
                    LEGS
                } else {
                    TRUE
                }
            })
            .collect();
        let country = if on("names") && rnd(3) == 0 {
            "Mexico, Peru"
        } else {
            "Mexico"
        };
        let tag = format!("orders{round}");
        let (u, dir) = (user(&tag), env().join(&tag));
        // Each key read walks every user's folder, so a finished history must not stay.
        let _gone = Gone([u.clone(), dir.clone()]);
        let file = D::answers_file(&u);
        let head = env().join(format!("{tag}-head.toml"));
        let put_head = || {
            std::fs::write(
                &head,
                "pr_date = \"2021-06-01\"\nsign_date = \"2026-12-31\"\n",
            )
            .unwrap();
            run(&u, &["put", head.to_str().unwrap()]).unwrap();
        };
        put_head();
        let mut whole: Vec<(usize, u64)> = (0..n).map(|i| (i, written[i])).collect();
        if on("old") && rnd(3) == 0 {
            whole.push((0, OLD));
        }
        let mut known = Known::new(n);
        // What each kept version of the draft knew.
        let mut versions: std::collections::HashMap<String, Known> = Default::default();
        // `need_put`: a state only a `put` settles (the rule: a stay seen before answers
        // nothing).
        let mut need_put = false;
        // Trips whose last file named another country.
        let mut moved = vec![false; n];
        // Once a file named another country, that warning is true and may stay.
        let mut ever_moved = false;
        // The only warnings that may outlast a correct record. `planned`: a file gave the
        // trip a planned end after its true return. `older`: rows whose days an older
        // version dropped.
        let mut planned = vec![false; n];
        let mut older = vec![0u64; n];
        let mut dayless = false;
        let mut clock = "2026-06-01".to_string();
        let mut last: Vec<Vec<(usize, u64)>> = vec![];
        let mut log: Vec<String> = vec![];
        // Moves to make next, in order: a plan read, `put`, lived, read again and then the
        // `put` undone. Random moves can come between them.
        let mut script: Vec<u64> = vec![];
        let mut before_put: Option<String> = None;
        let mut steps = 4 + rnd(9);
        while steps > 0 {
            steps -= 1;
            let ahead = trips[n - 1].0.as_str() >= "2026-05-01" && clock < trips[n - 1].1;
            if on("short") && script.is_empty() && ahead && rnd(3) == 0 {
                script = vec![0, 9, 18, 0, 13];
                steps += 5;
            }
            clock = after(&clock, rnd(60) as i64);
            let mut today = clock.clone();
            let mut before = known.clone();
            let part = |rnd: &mut dyn FnMut(u64) -> u64| {
                let keep = rnd(n as u64) as usize;
                whole
                    .iter()
                    .copied()
                    .filter(|(i, _)| *i == keep || rnd(3) == 0)
                    .collect::<Vec<_>>()
            };
            let base = |rnd: &mut dyn FnMut(u64) -> u64| {
                if rnd(2) == 0 {
                    whole.clone()
                } else {
                    part(rnd)
                }
            };
            let mut name = "";
            let scripted = !script.is_empty() && rnd(4) != 0;
            let files = match if scripted { script.remove(0) } else { rnd(20) } {
                0 => Some(vec![whole.clone()]),
                1 => Some(vec![part(&mut rnd)]),
                2 => {
                    let mut f = base(&mut rnd);
                    let k = rnd(f.len() as u64) as usize;
                    f[k].1 = [OPEN, OPEN, DAYLESS, SWAPPED, NOCOUNTRY][rnd(5) as usize];
                    // Often with another stay on the same start day beside it.
                    if rnd(2) == 0 {
                        let near = [NEAR_ABROAD, NEAR_CANADA][rnd(2) as usize];
                        f.push((f[k].0, near));
                    }
                    Some(vec![f])
                }
                // The last trip with a planned end day, as written while still away.
                3 => {
                    let mut f = whole.clone();
                    f[n - 1].1 = PLANNED;
                    if rnd(2) == 0 {
                        f.push((n - 1, [NEAR_ABROAD, NEAR_CANADA][rnd(2) as usize]));
                    }
                    Some(vec![f])
                }
                // A file with nothing readable, then one with only a bad row.
                4 => Some(vec![vec![]]),
                5 => Some(vec![vec![(rnd(n as u64) as usize, OPEN)]]),
                6 => Some(vec![part(&mut rnd), part(&mut rnd)]),
                // A file with a stay beside a trip, with or without the trip.
                7 => {
                    let mut f = part(&mut rnd);
                    f.push((
                        rnd(n as u64) as usize,
                        [NEAR_ABROAD, NEAR_CANADA][rnd(2) as usize],
                    ));
                    Some(vec![f])
                }
                // A put of all, of some, or of some cut short.
                m @ 8..=12 => {
                    let mut mine = vec![];
                    for (i, (left, back)) in trips.iter().enumerate() {
                        let showed = !known.read[i].is_empty() || known.rows[i] != 0;
                        if !showed || (m >= 10 && rnd(2) == 0) {
                            continue;
                        }
                        let short = m >= 10 && on("shorten") && rnd(4) == 0;
                        // Any of the stays of a trip, one day off at times.
                        if m >= 10 && on("legs") && rnd(3) == 0 {
                            for (a, b) in legs(&(left.clone(), back.clone())) {
                                if rnd(2) == 0 {
                                    let cut = rnd(4) == 0 && after(&a, 1) < b;
                                    let b = if cut { after(&b, -1) } else { b };
                                    mine.push((a, b));
                                }
                            }
                            continue;
                        }
                        let back = if short { after(left, 1) } else { back.clone() };
                        mine.push((left.clone(), back));
                    }
                    put_country(&u, &tag, &mine, country, &today);
                    if scripted {
                        before_put = D::list_versions(&file).pop();
                    }
                    need_put = true;
                    log.push(format!("put {mine:?} {today}"));
                    // A repeat of the same file after a put.
                    (m == 8 && !last.is_empty()).then(|| last.clone())
                }
                13 | 14 => {
                    let kept = D::list_versions(&file);
                    if !kept.is_empty() {
                        let undo = kept.iter().position(|v| Some(v) == before_put.as_ref());
                        let k = match undo.filter(|_| scripted) {
                            Some(k) => k,
                            None => rnd(kept.len() as u64) as usize,
                        };
                        let lose = if on("lost") && !scripted { rnd(6) } else { 0 };
                        if matches!(lose, 1..=3) {
                            known = Known::new(n);
                            moved.fill(false);
                            // The draft kept before this restore knows nothing.
                            before = known.clone();
                        }
                        // With no draft to read (not one started again), `restore` takes the
                        // record of the files from the newest kept version, so the history
                        // still knows what that one knew.
                        if matches!(lose, 1 | 3)
                            && let Some(newest) = kept.last().and_then(|v| versions.get(v))
                        {
                            known.add(newest);
                        }
                        match lose {
                            1 => std::fs::remove_file(&file).unwrap(),
                            2 => {
                                std::fs::remove_file(&file).unwrap();
                                put_head();
                            }
                            3 => std::fs::write(&file, "damaged").unwrap(),
                            _ => {}
                        }
                        let r = run(&u, &["restore", &kept[k], "--today", &today]);
                        log.push(format!(
                            "restore #{k} of {} lose {lose} {today}",
                            kept.len()
                        ));
                        if let Err(e) = r {
                            bad.push(format!("seed {round}: restore: {e}: {log:?}"));
                            // A draft the engine left damaged is dropped, so the end check still runs.
                            std::fs::remove_file(&file).ok();
                            break;
                        }
                        known.add(
                            &versions
                                .get(&kept[k])
                                .cloned()
                                .unwrap_or_else(|| Known::new(n)),
                        );
                        need_put = true;
                    }
                    // Then an older export, with a finished trip cut short.
                    let done: Vec<usize> = (0..n).filter(|i| known.done[*i]).collect();
                    (on("short") && !done.is_empty() && (scripted || rnd(2) == 0)).then(|| {
                        let mut f = whole.clone();
                        let pick = match done.last() {
                            Some(last) if scripted => *last,
                            _ => done[rnd(done.len() as u64) as usize],
                        };
                        f[pick].1 = SHORT;
                        vec![f]
                    })
                }
                15 if on("main") => {
                    if file.exists() {
                        as_older_version(&u);
                        moved.fill(false);
                        need_put = true;
                        for i in 0..n {
                            older[i] |= known.rows[i];
                        }
                        log.push(format!("older version {today}"));
                    }
                    None
                }
                // Time passes with no new collect: a planned trip goes by.
                18 if on("later") => {
                    clock = after(&clock, 30 + rnd(200) as i64);
                    log.push(format!("later {clock}"));
                    None
                }
                16 | 17 if on("second") => {
                    name = "phone-";
                    Some(vec![part(&mut rnd)])
                }
                19 if on("country") => {
                    let mut f = base(&mut rnd);
                    let k = rnd(f.len() as u64) as usize;
                    f[k].1 = if f[k].1 == LEGS { MOVED_LEGS } else { MOVED };
                    Some(vec![f])
                }
                _ if !last.is_empty() => Some(last.clone()),
                _ => Some(vec![whole.clone()]),
            };
            if let Some(files) = files {
                collect_files(&u, &dir, &trips, &files, name, &today);
                let mut rows: Vec<(usize, u64)> = files.iter().flatten().copied().collect();
                // Another country changes nothing else about a row.
                for r in &mut rows {
                    let read = matches!(r.1, TRUE | LEGS | PLANNED | MOVED | MOVED_LEGS);
                    if read {
                        moved[r.0] = matches!(r.1, MOVED | MOVED_LEGS);
                        ever_moved |= moved[r.0];
                    }
                    r.1 = match r.1 {
                        MOVED => TRUE,
                        MOVED_LEGS => LEGS,
                        k => k,
                    };
                }
                for &(i, kind) in &rows {
                    let true_here = !known.read[i].is_empty() || rows.contains(&(i, written[i]));
                    // A row with no day at all cannot be told apart. A broken row of a
                    // stay already read, or read beside it, is not answered by that stay
                    // again. The same holds for a plan.
                    need_put |= kind == DAYLESS
                        || (matches!(kind, OPEN | SWAPPED | NOCOUNTRY) && true_here)
                        || (kind == PLANNED && (true_here || today.as_str() >= "2026-12-31"))
                        || kind == OLD
                        // No single stay of a trip written in parts has the days of the
                        // whole, so the row waits for a `put`.
                        || (matches!(kind, SWAPPED | NOCOUNTRY)
                            && written[i] == LEGS
                            && legs(&trips[i]).len() > 1);
                }
                for &(i, kind) in &rows {
                    match kind {
                        TRUE | PLANNED | LEGS => {
                            let back = &trips[i].1;
                            let reached = back.min(&today).clone();
                            known.read[i] = known.read[i].clone().max(reached);
                            known.done[i] |= kind != PLANNED && today > *back;
                            planned[i] |= kind == PLANNED;
                        }
                        OPEN | DAYLESS | SWAPPED | NOCOUNTRY => known.rows[i] |= 1 << kind,
                        _ => {}
                    }
                }
                dayless |= rows.iter().any(|r| r.1 == DAYLESS);
                log.push(format!("{name}{files:?} {today}"));
                last = files;
            }
            // A step may only let time pass.
            today.clone_from(&clock);
            for v in D::list_versions(&file) {
                versions.entry(v).or_insert_with(|| before.clone());
            }
            if !file.exists() {
                continue;
            }
            if let Some(i) = unnamed_country(&u, &moved, &trips, &today) {
                bad.push(format!(
                    "seed {round}: ready, silent about the country of trip {i}: {log:?}"
                ));
                break;
            }
            if let Some(out) = lost(&u, &known, &older, &trips, &today).filter(|l| !l.is_empty()) {
                bad.push(format!(
                    "seed {round}: ready, silent about {out:?}: {log:?}"
                ));
                break;
            }
        }
        // The other side: blocking everything, or warning on everything, does not pass.
        if !file.exists() {
            put_head();
        }
        let all = vec![true; n];
        let mine = |u: &Path| put_country(u, &tag, &trips, country, &clock);
        // The stay from before the window is new to a draft that never read it.
        let old_stay = whole.iter().any(|r| r.1 == OLD);
        if old_stay {
            collect_files(&u, &dir, &trips, std::slice::from_ref(&whole), "", &clock);
        }
        if need_put || old_stay {
            mine(&u);
        }
        collect_files(&u, &dir, &trips, std::slice::from_ref(&whole), "", &clock);
        let a = D::read_answers(&file).unwrap();
        let found = A::judge_answers(&a, &clock);
        let got: Option<i64> = found
            .iter()
            .find(|f| f.id == "presence")
            .and_then(|f| f.msg.split(' ').next()?.parse().ok());
        // A trip read from the file may join two that share a border day: one day each.
        let shared = trips.windows(2).filter(|w| w[0].1 == w[1].0).count() as i64;
        let want = true_count(&all, &trips);
        let blocked = found.iter().any(|f| f.id == "trips" && f.level == "FAIL");
        if blocked || got.is_none_or(|g| g > want || g < want - shared) {
            bad.push(format!(
                "seed {round}: not right at the end: {got:?}, truth {want}: {log:?}"
            ));
            continue;
        }
        mine(&u);
        let a = D::read_answers(&file).unwrap();
        let left: Vec<String> = A::judge_answers(&a, &clock)
            .into_iter()
            .filter(|f| f.id == "trips" && f.msg.contains("your `put`"))
            .map(|f| f.msg)
            .collect();
        let excused = |m: &str| {
            if let Some((_, rows)) = m.split_once("your `put` answered: ") {
                let rows = rows.rsplit_once("; check that").map_or(rows, |x| x.0);
                return rows.split("; ").all(|r| {
                    (dayless && r.contains("it gave no day"))
                        || (older.iter().any(|b| *b != 0) && r.contains("an older version"))
                });
            }
            // The end of a plan that the owner came home early from, or that a file still
            // gave after the return.
            let found: Vec<_> = range.captures_iter(m).collect();
            !found.is_empty()
                && found.iter().all(|c| {
                    (0..n).any(|i| {
                        planned[i]
                            && c[1] >= *after(&trips[i].1, -1).as_str()
                            && &c[2] <= "2026-12-31"
                    })
                })
        };
        let left: Vec<String> = left
            .into_iter()
            .filter(|m| !excused(m) && !(ever_moved && m.contains("another country")))
            .collect();
        if !left.is_empty() {
            bad.push(format!(
                "seed {round}: warns on a right record {left:?}: {log:?}"
            ));
        }
    }
    assert!(
        bad.is_empty(),
        "{} of {} sequences failed (seeds above):\n{}",
        bad.len(),
        seeds.len(),
        bad.join("\n")
    );
}

// ---- no travel row may disappear (issue #47) ----

const HEAD: &str = "start,end,city,country\n";
const OSLO: &str = "2024-02-01,2024-02-10,Oslo,Norway\n";

#[test]
fn restore_keeps_every_stay_and_row_the_files_showed() {
    let (u, _) = collect_nomads("record", &format!("{HEAD}{OSLO}"));
    recollect(
        &u,
        "record",
        &format!("{HEAD}{OSLO}2026-02-01,2026-10-01,Cancun,Mexico\n2026-10-05,,Lima,Peru\n"),
    );
    let first = D::list_versions(&D::answers_file(&u)).pop().unwrap();
    let (said, _) = run(&u, &["restore", &first]).unwrap();
    assert!(
        said.contains("2026-02-01 to 2026-10-01 (Mexico)") && said.contains("row 4"),
        "{said}"
    );
    let out = answers_of(&u);
    assert!(out.contains("ready: no"), "{out}");
    assert!(
        trip_fails(&out).contains("2026-02-01 to 2026-10-01"),
        "{out}"
    );
    assert!(trip_fails(&out).contains("row 4"), "{out}");
    let (police, _) = run(&u, &["police"]).unwrap();
    assert!(police.contains("not final"), "{police}");
}

#[test]
fn restore_undoes_a_later_put_so_what_it_answered_is_open_again() {
    let (u, _) = collect_nomads("unput", &format!("{HEAD}{OSLO}"));
    recollect(
        &u,
        "unput",
        &format!("{HEAD}{OSLO}2026-02-01,2026-10-01,Cancun,Mexico\n2026-10-05,,Lima,Peru\n"),
    );
    let before_put = D::read_answers(&D::answers_file(&u)).unwrap();
    put_trips(&u, "unput", &[("2024-02-01", "2024-02-10")], TODAY);
    assert!(trip_fails(&answers_of(&u)).is_empty());
    // The oldest version holds Oslo only, from before the longer file.
    let first = D::list_versions(&D::answers_file(&u)).swap_remove(1);
    run(&u, &["restore", &first]).unwrap();
    let fail = trip_fails(&answers_of(&u));
    assert!(
        fail.contains("2026-02-01 to 2026-10-01") && fail.contains("row 4"),
        "{fail}\n{before_put:?}"
    );
}

#[test]
fn a_draft_from_an_older_reader_is_not_ready() {
    for (tag, csv) in [
        ("older", format!("{HEAD}{OSLO}")),
        (
            "older-home",
            format!("{HEAD}2024-02-01,2024-02-10,Toronto,Canada\n"),
        ),
    ] {
        let (u, out) = collect_nomads(tag, &csv);
        assert!(trip_fails(&out).is_empty(), "{out}");
        // What an older version saved: the same answers, no version key, no record.
        let file = D::answers_file(&u);
        let mut old = D::read_answers(&file).unwrap();
        for k in ["_reader", "_seen", "_shown"] {
            old.remove(k);
        }
        D::write_answers(&file, &old).unwrap();
        let out = answers_of(&u);
        assert!(trip_fails(&out).contains("older version"), "{tag}: {out}");
        assert!(out.contains("ready: no"), "{out}");
        let (shown, _) = run(&u, &["show"]).unwrap();
        assert!(shown.contains("pr_date = \"2021-06-01\""), "{shown}");
        // Collecting the whole file again is enough, with or without a trip in it.
        let out = recollect(&u, tag, &csv);
        assert!(trip_fails(&out).is_empty(), "{tag}: {out}");
    }
}

#[test]
fn another_stay_on_the_same_start_day_answers_nothing() {
    for (tag, row, near) in [
        (
            "near-swapped",
            "2026-06-15,2026-02-01,Cancun,Mexico",
            "2026-06-15,2026-06-20,Tulum,Mexico",
        ),
        (
            "near-open",
            "2026-02-01,,Cancun,Mexico",
            "2026-02-01,2026-02-01,Mexico City,Mexico",
        ),
        (
            "near-nowhere",
            "2026-02-01,2026-07-01,Cancun,",
            "2026-02-01,2026-02-01,Toronto,Canada",
        ),
        (
            "near-plan",
            "2026-08-01,2026-12-31,Cancun,Mexico",
            "2026-08-01,2026-08-01,Mexico City,Mexico",
        ),
    ] {
        let plan = tag == "near-plan";
        let (u, _) = collect_nomads(tag, &format!("{HEAD}{OSLO}{row}\n{near}\n"));
        // Twice: once beside the row, and once more after it is gone.
        for _ in 0..2 {
            let out = recollect(&u, tag, &format!("{HEAD}{OSLO}{near}\n"));
            if plan {
                let fail = trip_fails(&out);
                assert!(fail.contains("2026-08-01 to 2026-12-31"), "{tag}: {out}");
            } else {
                assert!(trip_fails(&out).contains("row 3"), "{tag}: {out}");
            }
            assert!(out.contains("ready: no"), "{tag}: {out}");
        }
    }
    // A new stay that only shares the start day, abroad in another city or country.
    let (u, _) = collect_nomads("near-new", &format!("{HEAD}2026-02-01,,Cancun,Mexico\n"));
    for near in [
        "2026-02-01,2026-02-01,Mexico City,Mexico",
        "2026-02-01,2026-02-01,Cancun,Canada",
    ] {
        let out = recollect(&u, "near-new", &format!("{HEAD}{near}\n"));
        assert!(trip_fails(&out).contains("row 2"), "{near}: {out}");
    }
}

#[test]
fn a_stay_read_before_or_with_other_days_answers_nothing() {
    // The same city and days as the row, but the files showed it while the row was there.
    let open = "2026-02-01,,Cancun,Mexico";
    let day = "2026-02-01,2026-02-01,Cancun,Mexico";
    let (u, _) = collect_nomads("read", &format!("{HEAD}{OSLO}{open}\n{day}\n"));
    let out = recollect(&u, "read", &format!("{HEAD}{OSLO}{day}\n"));
    assert!(trip_fails(&out).contains("row 3"), "{out}");
    // A new stay on the row's start day that ends on another day than the row gave.
    let (u, _) = collect_nomads(
        "ends",
        &format!("{HEAD}2026-02-01,2026-07-01,Cancun,\n{OSLO}"),
    );
    let out = recollect(&u, "ends", &format!("{HEAD}{day}\n{OSLO}"));
    assert!(trip_fails(&out).contains("row 2"), "{out}");
    // Every day the row gave: the row clears.
    let whole = "2026-02-01,2026-07-01,Cancun,Mexico";
    let out = recollect(&u, "ends", &format!("{HEAD}{whole}\n{OSLO}"));
    assert!(!trip_fails(&out).contains("rows not read"), "{out}");
}

#[test]
fn a_put_of_part_of_the_trips_names_what_it_leaves_out() {
    let csv = format!(
        "{HEAD}{OSLO}2023-01-01,2023-06-01,Paris,France\n2026-02-01,,Cancun,Mexico\n2025-03-01,2025-09-01,Lima,Peru\n"
    );
    let (u, _) = collect_nomads("partial", &csv);
    let toml = env().join("partial-part.toml");
    std::fs::write(
        &toml,
        "[[trips]]\nleft = 2024-02-01\nreturned = 2024-02-10\ncountry = \"Norway\"\n",
    )
    .unwrap();
    let (said, code) = run(&u, &["put", toml.to_str().unwrap()]).unwrap();
    let named = |text: &str| {
        for gone in [
            "2023-01-01 to 2023-06-01 (France)",
            "2025-03-01 to 2025-09-01 (Peru)",
            "row 4",
            "2026-02-01",
        ] {
            assert!(text.contains(gone), "{gone}: {text}");
        }
        assert!(!text.contains("(Norway)"), "{text}");
    };
    assert_eq!(code, 0);
    named(&said);
    let out = answers_of(&u);
    named(&lines(&out, "WARN trips").join("\n"));
    // A later collect keeps the owner's trips and the warning.
    named(&lines(&recollect(&u, "partial", &csv), "WARN trips").join("\n"));
}

#[test]
fn a_planned_end_day_that_passed_still_warns() {
    let (u, _) = collect_nomads("passed", &format!("{HEAD}2026-08-01,2026-12-31,C,Mexico\n"));
    let file = D::answers_file(&u);
    let (out, _) = run(
        &u,
        &["answers", file.to_str().unwrap(), "--today", "2027-02-20"],
    )
    .unwrap();
    assert!(out.contains("a planned end day has passed"), "{out}");
}

#[test]
fn a_refused_file_names_its_rows() {
    let (u, _) = collect_nomads("refused", &format!("{HEAD}{OSLO}"));
    let f = env().join("refused-bad-nomads.csv");
    std::fs::write(&f, format!("{HEAD}2025-03-01,,Lima,Peru\n")).unwrap();
    let err = run(&u, &["collect", "nomads", f.to_str().unwrap()]).unwrap_err();
    assert!(err.contains("refused-bad-nomads.csv row 2"), "{err}");
}

// ---- second review of the travel record (PR #48) ----

const PARIS: &str = "2025-03-01,2025-03-10,Paris,France\n";

/// The `answers` lines about what a `put` answered.
fn put_warnings(out: &str) -> String {
    lines(out, "WARN trips")
        .into_iter()
        .filter(|l| l.contains("your `put`") || l.contains("older version"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn answers_on(u: &Path, today: &str) -> String {
    run(
        u,
        &[
            "answers",
            D::answers_file(u).to_str().unwrap(),
            "--today",
            today,
        ],
    )
    .unwrap()
    .0
}

#[test]
fn a_stay_is_answered_only_when_trips_cover_its_days() {
    // A shared border day, and a trip cut short.
    for (tag, csv, put, lost) in [
        (
            "dropped-neighbour",
            format!("{HEAD}{PARIS}2025-03-10,2025-09-01,Lima,Peru\n"),
            ("2025-03-01", "2025-03-10"),
            "2025-03-10 to 2025-09-01",
        ),
        (
            "cut-short",
            format!("{HEAD}2025-03-01,2025-09-01,Lima,Peru\n"),
            ("2025-03-01", "2025-03-02"),
            "2025-03-02 to 2025-09-01",
        ),
    ] {
        let (u, _) = collect_nomads(tag, &csv);
        put_trips(&u, tag, &[put], TODAY);
        let out = answers_of(&u);
        assert!(put_warnings(&out).contains(lost), "{out}");
    }
    // One day off at each end is a border day, not a lost one.
    let (u, _) = collect_nomads("slack", &format!("{HEAD}2025-03-01,2025-09-01,Lima,Peru\n"));
    put_as(&u, "slack", &[("2025-03-02", "2025-08-31", "Peru")]);
    let out = answers_of(&u);
    assert!(put_warnings(&out).is_empty(), "{out}");
}

#[test]
fn answered_stays_keep_their_days_whatever_order_they_were_put_in() {
    let lima = "2025-03-01,2025-09-01,Lima,Peru\n";
    let (u, _) = collect_nomads("unsorted", &format!("{HEAD}{lima}{OSLO}"));
    let oslo = [("2024-02-01", "2024-02-10")];
    put_trips(&u, "unsorted", &oslo, TODAY);
    recollect(
        &u,
        "unsorted",
        &format!("{HEAD}2023-01-01,2023-06-01,Paris,France\n"),
    );
    put_trips(&u, "unsorted", &oslo, TODAY);
    let out = answers_of(&u);
    for lost in ["2023-01-01 to 2023-06-01", "2025-03-01 to 2025-09-01"] {
        assert!(put_warnings(&out).contains(lost), "{out}");
    }
}

/// The record of `restored` survives a current draft that is gone.
#[test]
fn restore_keeps_the_record_of_the_restored_draft() {
    for (tag, row, named) in [
        (
            "gone-stay",
            "2025-03-01,2025-09-01,Lima,Peru\n",
            "2025-03-01 to 2025-09-01",
        ),
        (
            "gone-row",
            "2026-02-01,,Cancun,Mexico\n",
            "gone-row-nomads.csv row 3",
        ),
    ] {
        let u = user(tag);
        put_trips(&u, tag, &[], TODAY);
        recollect(&u, tag, &format!("{HEAD}{OSLO}{row}"));
        let toml = env().join(format!("{tag}-city.toml"));
        std::fs::write(&toml, "city = \"C\"\n").unwrap();
        run(&u, &["put", toml.to_str().unwrap()]).unwrap();
        let file = D::answers_file(&u);
        let last = D::list_versions(&file).pop().unwrap();
        std::fs::rename(&file, file.with_extension("away")).unwrap();
        run(&u, &["restore", &last]).unwrap();
        let out = answers_of(&u);
        assert!(trip_fails(&out).contains(named), "{out}");
    }
}

#[test]
fn restore_over_a_damaged_draft_keeps_it_and_says_so() {
    let (u, _) = collect_nomads("damaged", &format!("{HEAD}{OSLO}"));
    put_trips(&u, "damaged", &[("2024-02-01", "2024-02-10")], TODAY);
    let file = D::answers_file(&u);
    let last = D::list_versions(&file).pop().unwrap();
    std::fs::write(&file, "damaged bytes").unwrap();
    let (out, _) = run(&u, &["restore", &last]).unwrap();
    assert!(out.contains("could not be read"), "{out}");
    let kept: Vec<_> = std::fs::read_dir(D::citizenship_dir(&u))
        .unwrap()
        .flatten()
        .filter(|e| std::fs::read(e.path()).is_ok_and(|b| b == b"damaged bytes"))
        .collect();
    assert_eq!(kept.len(), 1, "{out}");
    let a = D::read_answers(&file).unwrap();
    assert!(a.contains_key("_shown"), "{a:?}");
}

#[test]
fn what_an_older_version_answered_is_named_in_words() {
    let csv = format!("{HEAD}{OSLO}2025-03-01,2025-09-01,Lima,\n2026-02-01,,Cancun,Mexico\n");
    let (u, _) = collect_nomads("older", &csv);
    put_trips(&u, "older", &[("2024-02-01", "2024-02-10")], TODAY);
    let out = answers_of(&u);
    assert!(!out.contains("()"), "{out}");
    as_older_version(&u);
    let out = answers_of(&u);
    assert!(put_warnings(&out).contains("older version"), "{out}");
    assert!(!out.contains("()"), "{out}");
}

#[test]
fn a_row_the_saved_trips_answer_stops_warning() {
    let csv = format!("{HEAD}{OSLO}2026-02-01,,Cancun,Mexico\n");
    let (u, _) = collect_nomads("answered", &csv);
    let put = |country: &str, back: &str| {
        let toml = env().join("answered-put.toml");
        std::fs::write(
            &toml,
            format!(
                "[[trips]]\nleft = \"2024-02-01\"\nreturned = \"2024-02-10\"\ncountry = \"Norway\"\n\
                 [[trips]]\nleft = \"2026-02-01\"\nreturned = \"{back}\"\ncountry = \"{country}\"\n"
            ),
        )
        .unwrap();
        run(&u, &["put", toml.to_str().unwrap()]).unwrap();
        answers_of(&u)
    };
    // Another country is not this row.
    let out = put("Peru", "2026-03-01");
    assert!(put_warnings(&out).contains("row 3"), "{out}");
    let out = put("Mexico", "2026-03-01");
    assert!(put_warnings(&out).is_empty(), "{out}");
}

#[test]
fn a_trip_put_before_its_return_day_warns_after_that_day() {
    let file = format!("{HEAD}2026-08-01,2026-08-20,Cancun,Mexico\n");
    let u = user("before-return");
    let f = env().join("before-return-nomads.csv");
    std::fs::write(&f, file).unwrap();
    run(
        &u,
        &[
            "collect",
            "nomads",
            f.to_str().unwrap(),
            "--today",
            "2026-08-10",
        ],
    )
    .unwrap();
    let trip = [("2026-08-01", "2026-08-20")];
    put_trips(&u, "before-return", &trip, "2026-08-10");
    let passed = |out: &str| {
        lines(out, "WARN trips")
            .join("\n")
            .contains("before its return")
    };
    assert!(!passed(&answers_on(&u, "2026-08-15")));
    let out = answers_on(&u, "2026-10-30");
    assert!(passed(&out), "{out}");
    put_trips(&u, "before-return", &trip, "2026-10-30");
    let out = answers_on(&u, "2026-10-30");
    assert!(!passed(&out), "{out}");
}

#[test]
fn a_draft_from_a_lower_reader_number_is_not_ready() {
    let (u, _) = collect_nomads("reader-number", &format!("{HEAD}{OSLO}"));
    let file = D::answers_file(&u);
    let mut a = D::read_answers(&file).unwrap();
    a.insert("_reader".into(), 0.into());
    D::write_answers(&file, &a).unwrap();
    let out = answers_of(&u);
    assert!(trip_fails(&out).contains("older version"), "{out}");
}

#[test]
fn the_evidence_page_says_police_is_not_final_while_trips_fail() {
    let u = user("police-page");
    let toml = env().join("police-page.toml");
    std::fs::write(&toml, "sign_date = \"2026-12-01\"\n").unwrap();
    run(&u, &["put", toml.to_str().unwrap()]).unwrap();
    recollect(
        &u,
        "police-page",
        &format!("{HEAD}{OSLO}2026-02-01,,C,Mexico\n"),
    );
    let page = || {
        run(&u, &["report"]).unwrap();
        std::fs::read_to_string(D::citizenship_dir(&u).join("evidence.html")).unwrap()
    };
    assert!(page().contains("Not final"));
    recollect(
        &u,
        "police-page",
        &format!("{HEAD}{OSLO}2026-02-01,2026-03-01,C,Mexico\n"),
    );
    assert!(!page().contains("Not final"));
}

// ---- named border days and answered warnings (issue #50) ----

fn put_as(u: &Path, tag: &str, trips: &[(&str, &str, &str)]) -> String {
    let mut text = String::new();
    for (left, back, country) in trips {
        text.push_str(&format!(
            "[[trips]]\nleft = \"{left}\"\nreturned = \"{back}\"\ncountry = \"{country}\"\n"
        ));
    }
    let toml = env().join(format!("{tag}-as.toml"));
    std::fs::write(&toml, text).unwrap();
    run(u, &["put", toml.to_str().unwrap(), "--today", TODAY])
        .unwrap()
        .0
}

fn warnings_of(u: &Path, today: &str) -> String {
    let a = D::read_answers(&D::answers_file(u)).unwrap();
    A::answered_warnings(&a, today).join("\n")
}

const TOUCHING: &str = "start,end,city,country\n2025-03-01,2025-03-10,Paris,France\n2025-03-10,2025-03-11,Lyon,France\n2025-03-11,2025-03-12,Nice,France\n2025-03-12,2025-03-20,Rome,Italy\n";

#[test]
fn a_day_between_two_touching_stays_is_named() {
    let (u, _) = collect_nomads("touch", TOUCHING);
    let said = put_as(
        &u,
        "touch",
        &[
            ("2025-03-01", "2025-03-10", "France"),
            ("2025-03-12", "2025-03-20", "Italy"),
        ],
    );
    assert!(said.contains("2025-03-10 to 2025-03-12 (France)"), "{said}");
    let two =
        format!("{HEAD}2025-03-01,2025-03-10,Paris,France\n2025-03-10,2025-03-20,Lyon,France\n");
    let (u, _) = collect_nomads("touch2", &two);
    let said = put_as(
        &u,
        "touch2",
        &[
            ("2025-03-01", "2025-03-09", "France"),
            ("2025-03-11", "2025-03-20", "France"),
        ],
    );
    assert!(said.contains("2025-03-09 to 2025-03-11"), "{said}");
}

#[test]
fn an_early_return_from_an_answered_plan_warns_and_does_not_block() {
    let plan = format!("{HEAD}2026-08-01,2026-12-31,Lima,Peru\n");
    let (u, _) = collect_nomads("back", &plan);
    put_as(&u, "back", &[("2026-08-01", "2026-12-31", "Peru")]);
    let f = env().join("back-nomads.csv");
    std::fs::write(&f, format!("{HEAD}2026-08-01,2026-11-07,Lima,Peru\n")).unwrap();
    run(
        &u,
        &["collect", "nomads", f.to_str().unwrap(), "--today", TODAY],
    )
    .unwrap();
    let said = put_as(&u, "back", &[("2026-08-01", "2026-11-07", "Peru")]);
    // Those days are still ahead.
    assert!(!said.contains("warning:"), "{said}");
    let said = warnings_of(&u, "2026-12-01");
    assert!(said.contains("2026-11-07 to 2026-12-01 (Peru)"), "{said}");
    let out = answers_on(&u, "2026-12-01");
    assert!(trip_fails(&out).is_empty(), "{out}");
    // Also after the planned end, and with a corrected file.
    let said = warnings_of(&u, "2027-03-01");
    assert!(said.contains("2026-11-07 to 2026-12-31 (Peru)"), "{said}");
}

#[test]
fn another_name_or_a_joined_name_answers_a_row() {
    let csv = format!("{HEAD}2025-03-10,,Lima,Peru\n2025-06-01,,Austin,USA\n");
    let (u, _) = collect_nomads("names", &csv);
    let said = put_as(
        &u,
        "names",
        &[
            ("2025-03-10", "2025-03-20", "France, Peru"),
            ("2025-06-01", "2025-06-20", "United States"),
        ],
    );
    assert!(!said.contains("warning:"), "{said}");
}

#[test]
fn a_stay_before_the_window_needs_no_trip() {
    let csv = format!("{HEAD}2018-03-01,2018-03-20,Paris,France\n{OSLO}");
    let (u, _) = collect_nomads("window", &csv);
    let head = env().join("window-head.toml");
    std::fs::write(&head, "sign_date = \"2026-12-31\"\n").unwrap();
    run(&u, &["put", head.to_str().unwrap()]).unwrap();
    let said = put_as(&u, "window", &[("2024-02-01", "2024-02-10", "Norway")]);
    assert!(!said.contains("warning:"), "{said}");
}

#[test]
fn a_put_that_changes_the_country_of_a_stay_warns_once() {
    let (u, _) = collect_nomads("moved", &format!("{HEAD}2025-01-01,2025-07-30,Lima,Peru\n"));
    let said = put_as(&u, "moved", &[("2025-01-01", "2025-07-30", "France")]);
    assert_eq!(said.matches("warning:").count(), 1, "{said}");
    assert!(
        said.contains("another country") && said.contains("2025-01-01 to 2025-07-30 (Peru)"),
        "{said}"
    );
}

#[test]
fn a_row_kept_without_days_and_a_restore_over_no_draft_say_only_what_is_true() {
    let csv = format!("{HEAD}{OSLO}2023-05-01,,Oslo,Norway\n");
    let (u, _) = collect_nomads("older-row", &csv);
    put_as(&u, "older-row", &[("2024-02-01", "2024-02-10", "Norway")]);
    as_older_version(&u);
    put_as(&u, "older-row", &[("2024-02-01", "2024-02-10", "Norway")]);
    let kept = D::list_versions(&D::answers_file(&u)).pop().unwrap();
    std::fs::remove_file(D::answers_file(&u)).unwrap();
    let (said, _) = run(&u, &["restore", &kept]).unwrap();
    assert!(!said.contains("is kept too"), "{said}");
    let said = put_as(&u, "older-row", &[("2024-02-01", "2024-02-10", "Norway")]);
    assert!(!said.contains("it gave no day"), "{said}");
}

// ---- a plan that came true is not silent (review of PR #52) ----

fn collect_on(u: &Path, tag: &str, rows: &str, today: &str) {
    let f = env().join(format!("{tag}-nomads.csv"));
    std::fs::write(&f, format!("{HEAD}{rows}")).unwrap();
    let path = f.to_str().unwrap();
    run(u, &["collect", "nomads", path, "--today", today]).unwrap();
}

const OSLO_PUT: [(&str, &str); 1] = [("2024-02-01", "2024-02-10")];

#[test]
fn a_planned_trip_left_out_of_a_put_is_named_once_it_has_passed() {
    let u = user("planned");
    let france = "2025-03-01,2025-03-20,Paris,France\n";
    collect_on(&u, "planned", france, "2026-09-15");
    let plan = format!("{france}2026-11-01,2026-12-15,Lima,Peru\n");
    collect_on(&u, "planned", &plan, "2026-09-16");
    put_trips(&u, "planned", &[("2025-03-01", "2025-03-20")], "2026-10-01");
    // Still ahead: not named yet.
    let said = warnings_of(&u, "2026-10-01");
    assert!(said.is_empty(), "{said}");
    for later in ["2027-01-10", "2027-08-01"] {
        let said = warnings_of(&u, later);
        assert!(said.contains("2026-11-01 to 2026-12-15 (Peru)"), "{said}");
    }
}

#[test]
fn a_stay_first_read_on_the_day_it_began_is_named_in_full() {
    let u = user("going");
    let rows = format!("{OSLO}2026-08-01,2026-08-20,Lima,Peru\n");
    collect_on(&u, "going", &rows, "2026-08-01");
    put_trips(&u, "going", &OSLO_PUT, "2026-08-25");
    let said = warnings_of(&u, "2026-08-25");
    assert!(said.contains("2026-08-01 to 2026-08-20 (Peru)"), "{said}");
}

#[test]
fn a_draft_that_holds_a_reading_day_opens_and_names_the_stay() {
    let u = user("main-draft");
    let rows = format!("{OSLO}2026-08-01,2026-08-20,Lima,Peru\n");
    collect_on(&u, "main-draft", &rows, "2026-07-15");
    let both = [OSLO_PUT[0], ("2026-08-01", "2026-08-20")];
    put_trips(&u, "main-draft", &both, "2026-07-15");
    collect_on(&u, "main-draft", &rows, "2026-10-01");
    // The version before kept the first day it read a stay.
    let file = D::answers_file(&u);
    let mut a = D::read_answers(&file).unwrap();
    for s in a.get_mut("_settled").and_then(Value::as_array_mut).unwrap() {
        s["seen"] = "2026-07-15".into();
    }
    D::write_answers(&file, &a).unwrap();
    put_trips(&u, "main-draft", &OSLO_PUT, "2026-10-05");
    let said = warnings_of(&u, "2026-10-05");
    assert!(said.contains("2026-08-01 to 2026-08-20 (Peru)"), "{said}");
}

#[test]
fn a_trip_that_ends_on_the_first_day_of_a_stay_does_not_cover_it() {
    let u = user("before-plan");
    let rows = "2026-07-01,2026-08-01,Paris,France\n2026-08-01,2026-08-20,Lima,Peru\n";
    collect_on(&u, "before-plan", rows, "2026-06-01");
    put_trips(
        &u,
        "before-plan",
        &[("2026-07-01", "2026-08-01")],
        "2026-06-01",
    );
    let said = warnings_of(&u, "2026-09-01");
    assert!(said.contains("2026-08-01 to 2026-08-20 (Peru)"), "{said}");
}

#[test]
fn a_stay_that_runs_into_the_window_is_named() {
    let u = user("edge");
    let rows = format!("2021-12-01,2022-02-10,Rome,Italy\n{OSLO}");
    collect_on(&u, "edge", &rows, TODAY);
    let head = env().join("edge-head.toml");
    std::fs::write(&head, "sign_date = \"2026-12-31\"\n").unwrap();
    run(&u, &["put", head.to_str().unwrap()]).unwrap();
    put_trips(&u, "edge", &OSLO_PUT, TODAY);
    let said = warnings_of(&u, TODAY);
    assert!(said.contains("2021-12-01 to 2022-02-10 (Italy)"), "{said}");
}

#[test]
fn a_stay_of_one_night_that_no_trip_touches_is_named() {
    let u = user("night");
    let rows = format!("{OSLO}2025-06-10,2025-06-11,Lima,Peru\n");
    collect_on(&u, "night", &rows, TODAY);
    put_trips(&u, "night", &OSLO_PUT, TODAY);
    let said = warnings_of(&u, TODAY);
    assert!(said.contains("2025-06-10 to 2025-06-11 (Peru)"), "{said}");
}

#[test]
fn every_row_not_read_that_a_put_left_out_is_named() {
    let u = user("two-rows");
    let rows = format!("{OSLO}2025-03-10,,Lima,Peru\n2025-06-01,,Austin,USA\n");
    collect_on(&u, "two-rows", &rows, TODAY);
    put_trips(&u, "two-rows", &OSLO_PUT, TODAY);
    let said = warnings_of(&u, TODAY);
    assert!(said.contains("[2025-03-10]"), "{said}");
    assert!(said.contains("[2025-06-01]"), "{said}");
}

#[test]
fn a_trip_that_only_touches_a_row_does_not_answer_it() {
    let u = user("touch-row");
    let rows = format!("{OSLO}2025-03-10,,Lima,Peru\n,2025-06-20,Austin,USA\n");
    collect_on(&u, "touch-row", &rows, TODAY);
    put_as(
        &u,
        "touch-row",
        &[
            ("2025-03-01", "2025-03-10", "Peru"),
            ("2025-06-20", "2025-06-30", "USA"),
        ],
    );
    let said = warnings_of(&u, TODAY);
    assert!(said.contains("[2025-03-10]"), "{said}");
    assert!(said.contains("[2025-06-20]"), "{said}");
}

// ---- no trip excuses a day it does not cover (second review of PR #52) ----

/// Collects the rows as read on 2026-06-01, `put`s the trips and gives the warnings of
/// 2027-01-10, when every day has passed.
fn warned_after(tag: &str, rows: &str, trips: &[(&str, &str, &str)]) -> String {
    let u = user(tag);
    collect_on(&u, tag, rows, "2026-06-01");
    put_as(&u, tag, trips);
    warnings_of(&u, "2027-01-10")
}

fn names_all(said: &str, gone: &[&str]) {
    for g in gone {
        assert!(said.contains(g), "{g}: {said}");
    }
}

#[test]
fn a_one_day_trip_on_the_first_day_of_a_longer_stay_leaves_it_named() {
    let rows = "2026-08-01,2026-08-01,Buffalo,United States\n2026-08-01,2026-08-20,Lima,Peru\n";
    let trip = [("2026-08-01", "2026-08-01", "United States")];
    let said = warned_after("one-day", rows, &trip);
    names_all(&said, &["2026-08-01 to 2026-08-20 (Peru)"]);
}

#[test]
fn a_shorter_plan_in_the_same_country_leaves_the_longer_one_named() {
    let rows = "2026-08-01,2026-12-20,Lima,Peru\n2026-08-01,2026-08-03,Cusco,Peru\n";
    let trip = [("2026-08-01", "2026-08-03", "Peru")];
    let said = warned_after("cusco", rows, &trip);
    names_all(&said, &["2026-08-03 to 2026-12-20 (Peru)"]);
}

#[test]
fn a_trip_that_runs_into_the_next_stay_leaves_the_rest_named() {
    let peru = "2026-08-01,2026-08-20,Lima,Peru\n";
    // One day too long.
    let rows = format!("2026-07-01,2026-08-01,Paris,France\n{peru}");
    let trip = [("2026-07-01", "2026-08-02", "France")];
    let said = warned_after("long", &rows, &trip);
    names_all(&said, &["2026-08-02 to 2026-08-20 (Peru)"]);
    // Exactly as the file shows it.
    let rows = format!("2026-07-01,2026-08-02,Paris,France\n{peru}");
    let said = warned_after("overlap", &rows, &trip);
    names_all(&said, &["2026-08-02 to 2026-08-20 (Peru)"]);
}

#[test]
fn a_side_trip_inside_a_stay_leaves_both_sides_named() {
    let rows = "2026-08-01,2026-12-20,Lima,Peru\n2026-09-01,2026-09-10,Santiago,Chile\n";
    let trip = [("2026-09-01", "2026-09-10", "Chile")];
    let said = warned_after("side", rows, &trip);
    names_all(
        &said,
        &["2026-08-01 to 2026-09-01", "2026-09-10 to 2026-12-20"],
    );
}

#[test]
fn two_trips_inside_one_stay_leave_the_gap_and_the_end_named() {
    let trips = [
        ("2026-08-01", "2026-08-10", "Peru"),
        ("2026-08-15", "2026-08-20", "Peru"),
    ];
    let said = warned_after("two-in-one", "2026-08-01,2026-08-30,Lima,Peru\n", &trips);
    names_all(
        &said,
        &[
            "2026-08-10 to 2026-08-15 (Peru)",
            "2026-08-20 to 2026-08-30 (Peru)",
        ],
    );
}

// ---- restore does not turn a finished stay back into a plan (third review of PR #52) ----

#[test]
fn a_restore_keeps_a_finished_stay_from_being_cut_short() {
    let u = user("reopened");
    let row = "2026-08-01,2026-08-20,Lima,Peru\n";
    collect_on(&u, "reopened", row, "2026-06-01");
    put_trips(
        &u,
        "reopened",
        &[("2026-08-01", "2026-08-20")],
        "2026-06-02",
    );
    collect_on(&u, "reopened", row, "2026-09-01");
    let before_put = D::list_versions(&D::answers_file(&u)).remove(0);
    run(&u, &["restore", &before_put, "--today", "2026-09-02"]).unwrap();
    let older = "2026-08-01,2026-08-10,Lima,Peru\n";
    collect_on(&u, "reopened", older, "2026-09-03");
    let out = answers_on(&u, "2026-09-03");
    let fail = trip_fails(&out);
    assert!(fail.contains("2026-08-01 to 2026-08-20 (Peru)"), "{out}");
}

#[test]
fn a_stay_is_named_on_its_first_day_and_on_its_last_day() {
    let u = user("edge-days");
    let rows = format!("{OSLO}2026-08-01,2026-08-20,Lima,Peru\n");
    collect_on(&u, "edge-days", &rows, "2026-06-01");
    put_trips(&u, "edge-days", &OSLO_PUT, "2026-06-01");
    for (today, gone) in [
        ("2026-08-01", "2026-08-01 to 2026-08-01 (Peru)"),
        ("2026-08-20", "2026-08-01 to 2026-08-20 (Peru)"),
    ] {
        let out = answers_on(&u, today);
        assert!(put_warnings(&out).contains(gone), "{today}: {out}");
    }
}

// ---- a day shared by two saved trips (issue #50 point 1) ----

/// `put`s only the PR date, so the tool works the sign day out itself.
fn put_pr(u: &Path, tag: &str, pr: &str) {
    let toml = env().join(format!("{tag}-pr.toml"));
    std::fs::write(&toml, format!("pr_date = \"{pr}\"\n")).unwrap();
    run(u, &["put", toml.to_str().unwrap()]).unwrap();
}

fn sign_day_of(u: &Path) -> String {
    let a = D::read_answers(&D::answers_file(u)).unwrap();
    a["sign_date"].as_str().unwrap().into()
}

fn shared_warning(out: &str) -> String {
    lines(out, "WARN trips")
        .into_iter()
        .filter(|l| l.contains("two saved trips share"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn a_day_two_put_trips_share_is_named() {
    let u = user("shareda");
    put_pr(&u, "shareda", "2021-06-01");
    let rows = "2025-03-01,2025-03-10,Paris,France\n2025-03-10,2025-03-11,Lyon,France\n2025-03-11,2025-03-12,Nice,France\n2025-03-12,2025-03-20,Rome,Italy\n";
    collect_on(&u, "shareda", rows, "2026-09-01");
    let pair = [("2025-03-01", "2025-03-11"), ("2025-03-11", "2025-03-20")];
    put_trips(&u, "shareda", &pair, "2026-09-02");
    let out = answers_on(&u, "2026-09-02");
    let warn = shared_warning(&out);
    assert!(warn.contains("2025-03-11"), "{out}");
    assert!(warn.contains("came home"), "{out}");
    assert!(trip_fails(&out).is_empty(), "it does not block: {out}");
    // With no file at all.
    let u = user("shareda2");
    put_pr(&u, "shareda2", "2021-06-01");
    put_trips(&u, "shareda2", &pair, "2026-09-02");
    assert!(shared_warning(&answers_on(&u, "2026-09-02")).contains("2025-03-11"));
    // Trips that share no day.
    let apart = [("2025-03-01", "2025-03-11"), ("2025-03-12", "2025-03-20")];
    put_trips(&u, "shareda2", &apart, "2026-09-02");
    let out = answers_on(&u, "2026-09-02");
    assert!(shared_warning(&out).is_empty(), "{out}");
}

#[test]
fn the_tools_own_sign_day_never_needs_a_shared_day() {
    let u = user("sharedb");
    put_pr(&u, "sharedb", "2024-02-01");
    let rows = "2025-03-01,2025-03-10,Paris,France\n2025-03-10,2025-03-14,Lyon,France\n2025-03-14,2025-03-20,Rome,Italy\n2025-03-20,2025-03-25,Wien,Austria\n2025-03-25,2025-04-02,Praha,Czechia\n";
    collect_on(&u, "sharedb", rows, "2026-06-01");
    let joined = sign_day_of(&u);
    let five = [
        ("2025-03-01", "2025-03-10"),
        ("2025-03-10", "2025-03-14"),
        ("2025-03-14", "2025-03-20"),
        ("2025-03-20", "2025-03-25"),
        ("2025-03-25", "2025-04-02"),
    ];
    put_trips(&u, "sharedb", &five, "2026-06-02");
    assert!(sign_day_of(&u) >= joined, "{} < {joined}", sign_day_of(&u));
    collect_on(&u, "sharedb", rows, "2026-06-03");
    assert!(sign_day_of(&u) >= joined, "{} < {joined}", sign_day_of(&u));
    let out = answers_on(&u, "2026-06-03");
    let warn = shared_warning(&out);
    for d in ["2025-03-10", "2025-03-14", "2025-03-20", "2025-03-25"] {
        assert!(warn.contains(d), "{d}: {out}");
    }
    // It says that the sign day moved.
    assert!(warn.contains("worked out the sign day"), "{out}");
    // A typed sign day stays, and the warning counts its shared days.
    let toml = env().join("sharedb-sign.toml");
    std::fs::write(&toml, "sign_date = \"2027-02-27\"\n").unwrap();
    run(&u, &["put", toml.to_str().unwrap()]).unwrap();
    collect_on(&u, "sharedb", rows, "2026-06-04");
    assert_eq!(sign_day_of(&u), "2027-02-27");
    let out = answers_on(&u, "2026-06-04");
    assert!(
        shared_warning(&out).contains("4 of the days counted"),
        "{out}"
    );
    // `status` says it too.
    let (status, _) = run(&u, &["status", "--today", "2026-06-04"]).unwrap();
    assert!(status.contains("two saved trips share"), "{status}");
}

#[test]
fn a_changed_country_of_an_answered_stay_is_named() {
    let row = |country: &str| format!("2024-03-01,2024-03-20,City,{country}\n");
    let (u, _) = collect_nomads("sylvania", &format!("{HEAD}{}", row("Freedonia")));
    let trip = |country| [("2024-03-01", "2024-03-20", country)];
    put_as(&u, "sylvania", &trip("Freedonia"));
    assert!(put_warnings(&answers_of(&u)).is_empty());
    collect_on(&u, "sylvania", &row("Sylvania"), TODAY);
    let named = |out: &str| {
        let warn = put_warnings(out);
        assert!(warn.contains("another country"), "{out}");
        assert!(warn.contains("(Sylvania)"), "{out}");
    };
    named(&answers_of(&u));
    let (police, _) = run(&u, &["police"]).unwrap();
    assert!(police.contains("Sylvania"), "{police}");
    // `status` and the police part of the evidence page name the country too.
    let (status, _) = run(&u, &["status"]).unwrap();
    let cert = status
        .lines()
        .filter(|l| l.contains("police_certificates"))
        .collect::<String>();
    assert!(
        cert.contains("another country") && cert.contains("Sylvania"),
        "{status}"
    );
    let (report, _) = run(&u, &["report"]).unwrap();
    let path = report
        .lines()
        .next()
        .unwrap()
        .trim_start_matches("report: ");
    let page = std::fs::read_to_string(path).unwrap();
    let part = page.split("<h2>Police certificates</h2>").nth(1).unwrap();
    let part = part.split("</section>").next().unwrap();
    assert!(
        part.contains("another country") && part.contains("Sylvania"),
        "{part}"
    );
    // The owner corrects the country, and the file agrees again.
    put_as(&u, "sylvania", &trip("Sylvania"));
    collect_on(&u, "sylvania", &row("Sylvania"), TODAY);
    let kept = D::list_versions(&D::answers_file(&u)).pop().unwrap();
    // The older draft names Freedonia: a restore keeps what the files showed last.
    run(&u, &["restore", &kept]).unwrap();
    named(&answers_of(&u));
    put_as(&u, "sylvania", &trip("Sylvania"));
    let out = answers_of(&u);
    assert!(!put_warnings(&out).contains("another country"), "{out}");
    // Days that also moved by one: still named.
    collect_on(&u, "sylvania", "2024-03-01,2024-03-19,City,Narnia\n", TODAY);
    assert!(put_warnings(&answers_of(&u)).contains("Narnia"));
}

#[test]
fn restore_prints_what_the_older_trips_miss() {
    let rows = "2025-03-01,2025-03-20,Lima,Peru\n";
    let (u, _) = collect_nomads("restore-miss", &format!("{HEAD}{rows}"));
    put_trips(&u, "restore-miss", &[("2025-03-01", "2025-03-10")], TODAY);
    put_trips(&u, "restore-miss", &[("2025-03-01", "2025-03-20")], TODAY);
    let kept = D::list_versions(&D::answers_file(&u)).pop().unwrap();
    let (out, _) = run(&u, &["restore", &kept]).unwrap();
    assert!(out.contains("2025-03-10 to 2025-03-20"), "{out}");
}

/// Two stays that touch on 2025-03-10. After a PR on 2024-02-01, the first sign day with
/// enough days is 2027-02-17 by the official count, and 2027-02-18 without that day.
const SHARED: [(&str, &str, &str); 2] = [
    ("2025-03-01", "2025-03-10", "France"),
    ("2025-03-10", "2025-03-20", "France"),
];

fn put_sign(u: &Path, tag: &str, sign: &str) -> String {
    let toml = env().join(format!("{tag}-sign.toml"));
    std::fs::write(&toml, format!("sign_date = \"{sign}\"\n")).unwrap();
    run(u, &["put", toml.to_str().unwrap()]).unwrap().0
}

#[test]
fn a_put_of_trips_that_share_a_day_says_so_at_once() {
    let u = user("put-shared");
    let said = put_as(&u, "put-shared", &SHARED);
    assert!(
        said.contains("two saved trips share these days: 2025-03-10"),
        "{said}"
    );
}

#[test]
fn trips_saved_in_the_wrong_order_share_a_day_too() {
    let u = user("shared-order");
    let said = put_as(&u, "shared-order", &[SHARED[1], SHARED[0]]);
    assert!(
        said.contains("two saved trips share these days: 2025-03-10"),
        "{said}"
    );
}

#[test]
fn a_same_day_trip_shares_no_day() {
    let u = user("same-day");
    let trip = |left, back| (left, back, "France");
    let long = trip("2025-03-01", "2025-03-10");
    let day_trip = trip("2025-03-10", "2025-03-10");
    for trips in [vec![long, day_trip], vec![day_trip, day_trip]] {
        put_as(&u, "same-day", &trips);
        let out = answers_of(&u);
        assert!(shared_warning(&out).is_empty(), "{trips:?}: {out}");
    }
    // A day trip between two longer trips hides nothing.
    let next = trip("2025-03-10", "2025-03-20");
    put_as(&u, "same-day", &[long, day_trip, next]);
    let out = answers_of(&u);
    assert!(shared_warning(&out).contains("2025-03-10"), "{out}");
}

#[test]
fn restore_prints_the_shared_day_warning() {
    let u = user("restore-shared");
    put_as(&u, "restore-shared", &SHARED);
    put_as(
        &u,
        "restore-shared",
        &[("2025-03-01", "2025-03-20", "France")],
    );
    let kept = D::list_versions(&D::answers_file(&u)).pop().unwrap();
    let (out, _) = run(&u, &["restore", &kept]).unwrap();
    assert!(
        out.contains("two saved trips share these days: 2025-03-10"),
        "{out}"
    );
}

#[test]
fn a_typed_sign_day_before_the_safe_day_is_called_too_early() {
    let u = user("early-sign");
    put_pr(&u, "early-sign", "2024-02-01");
    put_as(&u, "early-sign", &SHARED);
    let said = put_sign(&u, "early-sign", "2027-02-17");
    for out in [said, answers_of(&u)] {
        assert!(out.contains("2027-02-17 is too early"), "{out}");
        assert!(out.contains("2027-02-18"), "{out}");
    }
    // The typed day stays.
    assert_eq!(sign_day_of(&u), "2027-02-17");
    for safe in ["2027-02-18", "2027-03-25"] {
        let out = put_sign(&u, "early-sign", safe);
        assert!(out.contains("of the days counted"), "{out}");
        assert!(!out.contains("too early"), "{out}");
    }
}

#[test]
fn a_put_of_trips_works_out_the_sign_day_again() {
    let row = |left: &str, back: &str| format!("{left},{back},City,France\n");
    // The joined absence: the sign day the tool must reach.
    let joined = user("again-joined");
    put_pr(&joined, "again-joined", "2024-02-01");
    collect_on(
        &joined,
        "again-joined",
        &row("2025-03-01", "2025-03-20"),
        TODAY,
    );
    let want = sign_day_of(&joined);
    // A file with a shorter trip gives an earlier day; then the owner puts two trips.
    let u = user("again");
    put_pr(&u, "again", "2024-02-01");
    collect_on(&u, "again", &row("2025-03-01", "2025-03-05"), TODAY);
    assert!(sign_day_of(&u) < want);
    put_as(&u, "again", &SHARED);
    assert_eq!(sign_day_of(&u), want);
}

#[test]
fn a_saved_sign_day_that_needs_shared_days_is_named() {
    let u = user("stale-sign");
    put_pr(&u, "stale-sign", "2024-02-01");
    put_as(&u, "stale-sign", &SHARED);
    // As an older version saved it: worked out by the tool, with the shared day in Canada.
    let file = D::answers_file(&u);
    let mut a = D::read_answers(&file).unwrap();
    assert_eq!(a["_sources"]["sign_date"], "derived");
    a.insert("sign_date".into(), json!("2027-02-17"));
    D::write_answers(&file, &a).unwrap();
    let out = answers_of(&u);
    assert!(
        shared_warning(&out).contains("the saved sign day 2027-02-17 needs shared days"),
        "{out}"
    );
}

#[test]
fn restore_keeps_the_newer_country_of_an_answered_stay() {
    let row = |country: &str| format!("2024-03-01,2024-03-20,City,{country}\n");
    let (u, _) = collect_nomads("newer-answered", &format!("{HEAD}{}", row("Freedonia")));
    let trip = [("2024-03-01", "2024-03-20", "Freedonia")];
    put_as(&u, "newer-answered", &trip);
    // The second put keeps a draft in which the stay is answered as Freedonia.
    put_as(&u, "newer-answered", &trip);
    let kept = D::list_versions(&D::answers_file(&u)).pop().unwrap();
    collect_on(&u, "newer-answered", &row("Sylvania"), TODAY);
    run(&u, &["restore", &kept]).unwrap();
    let out = answers_of(&u);
    assert!(put_warnings(&out).contains("(Sylvania)"), "{out}");
}

#[test]
fn restore_keeps_the_newer_country_of_a_shown_stay() {
    let row = |country: &str| format!("2024-03-01,2024-03-20,City,{country}\n");
    let (u, _) = collect_nomads("newer-shown", &format!("{HEAD}{}", row("Freedonia")));
    // This put keeps a draft in which the stay is shown, and not answered.
    put_sign(&u, "newer-shown", "2026-11-09");
    let kept = D::list_versions(&D::answers_file(&u)).pop().unwrap();
    collect_on(&u, "newer-shown", &row("Sylvania"), TODAY);
    let trip = |country| [("2024-03-01", "2024-03-20", country)];
    put_as(&u, "newer-shown", &trip("Sylvania"));
    run(&u, &["restore", &kept]).unwrap();
    // The old country again: the file said Sylvania last, so the put is told.
    let said = put_as(&u, "newer-shown", &trip("Freedonia"));
    assert!(said.contains("another country"), "{said}");
    assert!(said.contains("(Sylvania)"), "{said}");
    // The new country: nothing is left to say.
    let said = put_as(&u, "newer-shown", &trip("Sylvania"));
    assert!(!said.contains("another country"), "{said}");
}

#[test]
fn a_put_of_only_the_pr_date_or_the_temporary_days_warns_of_shared_days() {
    let u = user("put-only");
    put_as(&u, "put-only", &SHARED);
    for (tag, text) in [
        ("pr", "pr_date = \"2024-02-01\"\n"),
        (
            "temp",
            "[[temp_periods]]\nfrom = \"2023-01-01\"\nto = \"2023-02-01\"\n",
        ),
    ] {
        let toml = env().join(format!("put-only-{tag}.toml"));
        std::fs::write(&toml, text).unwrap();
        let (said, _) = run(&u, &["put", toml.to_str().unwrap()]).unwrap();
        assert!(
            said.contains("two saved trips share these days"),
            "{tag}: {said}"
        );
    }
}

#[test]
fn a_past_sign_day_that_is_too_early_names_the_true_first_day() {
    let u = user("past-sign");
    put_pr(&u, "past-sign", "2023-02-01");
    put_as(&u, "past-sign", &SHARED);
    // 1,113 days after PR, the first day with enough days, and it is before today.
    let said = put_sign(&u, "past-sign", "2026-02-17");
    assert!(said.contains("2026-02-17 is too early"), "{said}");
    // A day that has passed is refused as a sign day, so the day named is from today on.
    assert!(
        said.contains("from today, the first day with enough days is 2026-11-07"),
        "{said}"
    );
}

#[test]
fn a_sign_day_short_even_with_the_shared_days_is_said_once() {
    let u = user("short-sign");
    put_pr(&u, "short-sign", "2024-02-01");
    put_as(&u, "short-sign", &SHARED);
    put_sign(&u, "short-sign", "2027-02-10");
    let out = answers_of(&u);
    assert!(
        lines(&out, "FAIL presence")
            .join("")
            .contains("even with the shared days, your sign day 2027-02-10 is too early"),
        "{out}"
    );
    assert_eq!(out.matches("too early").count(), 1, "{out}");
}

#[test]
fn a_too_early_day_named_is_never_before_the_typed_day() {
    let mut seed = 0x9e37_79b9_u64;
    let mut roll = move |n: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % n
    };
    let first = chrono::NaiveDate::from_ymd_opt(2021, 1, 1).unwrap();
    let day = |n: u64| A::iso(first + chrono::Duration::days(n as i64));
    let mut named = 0;
    for _ in 0..1500 {
        let mut trips = vec![];
        let mut at = 400 + roll(600);
        for _ in 0..1 + roll(4) {
            let back = at + 1 + roll(400);
            trips.push(json!({"left": day(at), "returned": day(back), "country": "France"}));
            // Half of the next trips start on the day this one ends.
            at = back + roll(2) * roll(200);
        }
        let pr = day(roll(300));
        let spans: Vec<(String, String)> = trips
            .iter()
            .map(|t| {
                let s = |k: &str| t[k].as_str().unwrap().to_string();
                (s("left"), s("returned"))
            })
            .collect();
        // Type a day near the first day the official count allows.
        let Some(official) =
            presence(&pr, &pr, &spans, &[], &pr).and_then(|p| p.earliest_with_shared)
        else {
            continue;
        };
        let near = A::parse_day(&official).unwrap() + chrono::Duration::days(roll(3) as i64);
        let sign = A::iso(near);
        let mut a = A::Answers::new();
        a.insert("pr_date".into(), json!(pr));
        a.insert("sign_date".into(), json!(sign));
        a.insert("trips".into(), Value::Array(trips));
        let Some(said) = A::shared_day_warning(&a, "2026-11-07") else {
            continue;
        };
        if let Some((_, rest)) = said.split_once("the first day with enough days is ") {
            named += 1;
            assert!(rest[..10] > sign[..], "{sign}: {said}\n{a:?}");
        }
    }
    assert!(named > 100, "only {named} lists named a day");
}

#[test]
fn a_safe_day_before_the_typed_day_is_not_named() {
    // Days before a long absence are safe, and the typed day after it is not.
    let mut a = A::Answers::new();
    a.insert("pr_date".into(), json!("2020-01-01"));
    a.insert("sign_date".into(), json!("2026-08-01"));
    a.insert(
        "trips".into(),
        json!([
            {"left": "2023-06-01", "returned": "2024-06-01", "country": "France"},
            {"left": "2024-06-01", "returned": "2025-06-03", "country": "France"},
        ]),
    );
    let said = A::shared_day_warning(&a, "2024-01-01").unwrap();
    assert!(said.contains("2026-08-01 is too early"), "{said}");
    if let Some((_, rest)) = said.split_once("the first day with enough days is ") {
        assert!(rest[..10] > *"2026-08-01", "{said}");
    }
}

fn put_text(u: &Path, tag: &str, text: &str) -> String {
    let toml = env().join(format!("{tag}-text.toml"));
    std::fs::write(&toml, text).unwrap();
    run(u, &["put", toml.to_str().unwrap()]).unwrap().0
}

/// `--answers` may name a draft anywhere. No folder of the owner around it changes.
#[cfg(unix)]
#[test]
fn a_draft_outside_the_private_folder_changes_no_folder_of_the_owner() {
    use std::os::unix::fs::PermissionsExt;
    let u = user("own-folders");
    let top = env().parent().unwrap().join("owner");
    let around = [
        top.clone(),
        top.join("paperwork"),
        top.join("paperwork/repo"),
    ];
    std::fs::create_dir_all(&around[2]).unwrap();
    for f in &around {
        std::fs::set_permissions(f, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let kept = |step: &str| {
        let modes = around
            .clone()
            .map(|f| std::fs::metadata(f).unwrap().permissions().mode() & 0o777);
        assert_eq!(modes, [0o755; 3], "{step}");
    };
    let file = around[2].join("draft.sqv");
    let answers = file.to_str().unwrap();
    let toml = env().join("own-folders.toml");
    for step in ["first put (write_sealed)", "second put (keep_version)"] {
        std::fs::write(&toml, "uci = \"0000000042\"\n").unwrap();
        run(&u, &["put", toml.to_str().unwrap(), "--answers", answers]).unwrap();
        kept(step);
    }
    let image = env().join("own-folders.png");
    std::fs::write(&image, b"SYNTH").unwrap();
    D::add_proof(&file, "uci", &image, "SYNTH", None, None, TODAY).unwrap();
    kept("proof");
    run(&u, &["report", "--answers", answers]).unwrap();
    kept("report");
}

/// The lines of `out` that say the sign day does not have enough days.
fn too_early_said(out: &str) -> usize {
    out.matches("too early").count()
}

/// Two stays in France share 2024-06-01. PR 2024-02-01: 2027-03-31 is enough only with the
/// shared day, 2027-04-01 is the first day with enough days.
const PAIR: &str = "pr_date = \"2024-02-01\"\ntemp_periods = []\n[[trips]]\nleft = \"2024-05-01\"\nreturned = \"2024-06-01\"\ncountry = \"France\"\n[[trips]]\nleft = \"2024-06-01\"\nreturned = \"2024-07-01\"\ncountry = \"France\"\n";

#[test]
fn each_command_says_a_too_early_sign_day_exactly_once() {
    for (tag, sign, times) in [
        ("once-short", "2027-02-10", 1),
        ("once-shared", "2027-03-31", 1),
        ("once-enough", "2027-04-01", 0),
    ] {
        let u = user(tag);
        put_text(&u, tag, PAIR);
        let put = put_text(&u, tag, &format!("sign_date = \"{sign}\"\n"));
        put_text(&u, tag, "city = \"Toronto\"\n");
        let newest = D::list_versions(&D::answers_file(&u)).pop().unwrap();
        let restore = run(&u, &["restore", &newest]).unwrap().0;
        for (command, out) in [
            ("put", put),
            ("restore", restore),
            ("answers", answers_of(&u)),
            ("status", run(&u, &["status"]).unwrap().0),
            ("show", run(&u, &["show"]).unwrap().0),
        ] {
            assert_eq!(too_early_said(&out), times, "{tag} {command}: {out}");
            if times == 1 {
                assert!(out.contains("2027-04-01"), "{tag} {command}: {out}");
                assert!(
                    out.contains("1 of the days counted for your sign day is a shared day"),
                    "{tag} {command}: {out}"
                );
            }
        }
    }
}

#[test]
fn a_first_day_the_tool_would_refuse_is_never_named() {
    // A typed day in the past: the day named is not in the past too.
    let u = user("named-past");
    put_text(&u, "named-past", &PAIR.replace("2024-", "2022-"));
    let out = put_text(&u, "named-past", "sign_date = \"2025-01-01\"\n");
    assert_eq!(too_early_said(&out), 1, "{out}");
    let named = out.split_once("enough days is ").map(|(_, r)| &r[..10]);
    assert!(named.is_none_or(|d| d >= TODAY), "{out}");
    // Near 2100: no day after it is named.
    let u = user("named-2100");
    let late = PAIR
        .replace("2024-02-01", "2099-02-01")
        .replace("2024-", "2099-");
    put_text(&u, "named-2100", &late);
    let out = put_text(&u, "named-2100", "sign_date = \"2100-12-01\"\n");
    for text in [out, answers_of(&u)] {
        assert!(!text.contains("2101-") && !text.contains("2102-"), "{text}");
    }
}

/// A long stay in Mexico, and every part a police answer needs but the one left out.
fn abroad(u: &Path, tag: &str, without: &str) {
    let mut a = base();
    a.insert(
        "trips".into(),
        json!([{"left": "2025-01-01", "returned": "2025-08-01", "country": "Mexico"}]),
    );
    a.insert("sign_date".into(), json!("2028-06-01"));
    a.remove(without);
    if without.is_empty() {
        a.insert("sign_date".into(), json!("9999-12-31"));
    }
    D::write_answers(&D::answers_file(u), &a).unwrap();
    let _ = tag;
}

/// What each command says about one draft.
fn every_command(u: &Path) -> Vec<(&'static str, String)> {
    let mut said = shown(u);
    // Each report has its own path. A timer from an earlier report cannot remove this page.
    static REPORT_NUMBER: AtomicUsize = AtomicUsize::new(0);
    let number = REPORT_NUMBER.fetch_add(1, Ordering::Relaxed);
    let folder = u.join(format!("report-{number}"));
    let draft = folder.join("answers.sqv");
    let answers = D::read_answers(&D::answers_file(u)).unwrap();
    D::write_answers(&draft, &answers).unwrap();
    let (report, _) = run(u, &["report", "--answers", draft.to_str().unwrap()]).unwrap();
    let page = report
        .lines()
        .next()
        .and_then(|line| line.strip_prefix("report: "))
        .unwrap();
    let html = std::fs::read_to_string(page);
    std::fs::remove_dir_all(folder).unwrap();
    said.push(("report", html.unwrap()));
    said
}

#[test]
fn a_row_that_cannot_be_used_is_said_by_every_command() {
    let japan = json!({"left": "2025-09-01", "returned": "2026-06-01", "country": "Japan"});
    let trip = json!({"left": "2025-01-01", "returned": "2025-08-01", "country": "Mexico",
        "stays": [{"country": "Mexico", "from": "2025-01-01", "to": "2025-08-01"}]});
    let home = json!({"from": "2022-01-01", "to": "2024-01-31", "country": "Mexico"});
    let canada = json!({"from": "2024-02-01", "to": "present", "country": "Canada"});
    let draft = |trips: Value, home: Value| {
        let mut a = base();
        a.insert("pr_date".into(), json!("2024-02-01"));
        a.insert("sign_date".into(), json!("2028-06-01"));
        a.insert("trips".into(), trips);
        a.insert("addresses".into(), json!([canada, home]));
        a
    };
    let mut cases: Vec<(String, A::Answers, bool)> = vec![];
    let days = [
        json!(null),
        json!("2025-13-01"),
        json!("2025-02-30"),
        json!("2025-08"),
        json!("0001-01-01"),
        json!("2101-01-01"),
    ];
    for (row, fields) in [
        ("home", ["from", "to", "country"]),
        ("trip", ["left", "returned", "country"]),
        ("stay", ["from", "to", "country"]),
    ] {
        for field in fields {
            let mut bad = if field == "country" {
                vec![json!(null), json!(""), json!(" ")]
            } else {
                days.to_vec()
            };
            // No end day means still there.
            if (row, field) == ("home", "to") {
                bad.remove(0);
            }
            // It ends before it starts.
            if field == "to" || field == "returned" {
                bad.push(json!("2020-01-01"));
            }
            for value in bad {
                let (mut t, mut h) = (trip.clone(), home.clone());
                let at = match row {
                    "home" => &mut h,
                    "trip" => &mut t,
                    _ => &mut t["stays"][0],
                };
                at[field] = value.clone();
                let presence = row == "trip" && field != "country";
                cases.push((
                    format!("{row} {field} {value}"),
                    draft(json!([t]), h),
                    presence,
                ));
            }
        }
    }
    // A country already named does not hide what cannot be told.
    let mut broken = home.clone();
    broken["to"] = json!("2025-13-01");
    cases.push(("japan".into(), draft(json!([japan]), broken), false));
    // A list or a part of a trip that is not a list.
    let mut stays = trip.clone();
    stays["stays"] = json!("Mexico");
    let not_lists = [
        ("trips", draft(json!("Mexico"), home.clone())),
        ("stays", draft(json!([stays]), home.clone())),
        ("addresses", {
            let mut a = draft(json!([trip]), home.clone());
            a.insert("addresses".into(), json!("Mexico"));
            a
        }),
    ];
    for (name, a) in not_lists {
        let said = A::police_countries(&a).unknown.unwrap_or_default();
        let list = format!("`{name}` is not a list");
        assert!(said.contains(&list), "{name}: {said}");
    }
    let u = user("rows");
    for (name, a, presence) in cases {
        D::write_answers(&D::answers_file(&u), &a).unwrap();
        let mut b = a.clone();
        b.remove("police_certificates");
        let collected = C::derive(&b, &[], TODAY, &[0xab; 32]);
        assert_ne!(
            collected.get("police_certificates"),
            Some(&json!([])),
            "{name} collect"
        );
        for (command, out) in every_command(&u) {
            assert!(
                out.contains("cannot tell if a police certificate is needed"),
                "{name} {command}: {out}"
            );
            assert!(
                !out.contains("no police certificate needed") && !out.contains("None needed"),
                "{name} {command}: {out}"
            );
            assert!(!out.contains("from  ("), "{name} {command}: {out}");
            // The police part of the page says it itself, not only the row of the list.
            if command == "report" {
                assert!(
                    out.contains("<p>cannot tell if a police certificate is needed"),
                    "{name} {command}: {out}"
                );
            }
            if name == "japan" {
                assert!(out.contains("Japan"), "{name} {command}: {out}");
            }
            if presence && command != "police" {
                assert!(
                    out.contains("cannot tell if you have enough days"),
                    "{name} {command}: {out}"
                );
                assert!(!out.contains("OK presence"), "{name} {command}: {out}");
            }
        }
    }
}

#[test]
fn a_broken_row_of_the_day_count_gives_no_ok_and_no_sign_day() {
    let trip = json!({"left": "2025-01-01", "returned": "2025-08-01", "country": "Mexico"});
    let visit = json!({"from": "2023-01-01", "to": "2023-06-01", "status": "visitor"});
    let mut whole = base();
    whole.insert("trips".into(), json!([trip]));
    whole.insert("temp_periods".into(), json!([visit]));
    let derived = |a: &A::Answers| {
        let mut b = a.clone();
        b.remove("sign_date");
        C::derive(&b, &[], TODAY, &[0xab; 32])
            .get("sign_date")
            .is_some_and(|d| !d.is_null())
    };
    assert!(derived(&whole), "a whole draft gets a sign day");
    for (k, field) in [
        ("trips", "left"),
        ("trips", "returned"),
        ("temp_periods", "from"),
        ("temp_periods", "to"),
    ] {
        for value in [json!(null), json!("2025-13-01"), json!("2101-01-01")] {
            let mut a = whole.clone();
            at(&mut a, k)[0][field] = value.clone();
            let name = format!("{k} {field} {value}");
            let found = A::judge_answers(&a, TODAY);
            let presence: Vec<_> = found.iter().filter(|f| f.id == "presence").collect();
            let row = format!("`{k}` row 1: `{field}`");
            assert!(
                presence.iter().any(|f| f.msg.contains(&row)),
                "{name}: {:?}",
                presence.iter().map(|f| &f.msg).collect::<Vec<_>>()
            );
            assert!(
                presence
                    .iter()
                    .all(|f| f.level == "FAIL" || f.msg.contains("cannot tell")),
                "{name}: {:?}",
                presence.iter().map(|f| &f.msg).collect::<Vec<_>>()
            );
            assert!(!derived(&a), "{name} collect");
        }
    }
}

#[test]
fn a_home_with_no_end_day_is_lived_in_still() {
    let mut a = base();
    a.insert("sign_date".into(), json!("2028-06-01"));
    a.insert("trips".into(), json!([]));
    a.insert(
        "addresses".into(),
        json!([{"from": "2027-01-01", "country": "Mexico"}]),
    );
    let u = user("open-home");
    D::write_answers(&D::answers_file(&u), &a).unwrap();
    let out = run(&u, &["police"]).unwrap().0;
    assert!(out.starts_with("Mexico: needed"), "{out}");
    assert!(!out.contains("cannot tell"), "{out}");
}

#[test]
fn a_police_answer_that_cannot_be_worked_out_is_never_none_needed() {
    let u = user("cannot-sign");
    abroad(&u, "cannot-sign", "");
    let police = run(&u, &["police"]).unwrap().0;
    let answers = answers_of(&u);
    let status = run(&u, &["status"]).unwrap().0;
    let show = run(&u, &["show"]).unwrap().0;
    let (report, _) = run(&u, &["report"]).unwrap();
    let page = report
        .split_whitespace()
        .find(|w| w.ends_with("evidence.html"))
        .unwrap()
        .to_string();
    let page = std::fs::read_to_string(page).unwrap();
    for (command, out) in [
        ("police", police),
        ("answers", answers),
        ("status", status),
        ("show", show),
        ("report", page),
    ] {
        assert!(
            out.contains("cannot tell if a police certificate is needed")
                && out.contains("sign_date"),
            "{command}: {out}"
        );
        assert!(
            !out.contains("no police certificate needed") && !out.contains("None needed"),
            "{command}: {out}"
        );
    }
    for missing in ["sign_date", "trips", "addresses"] {
        let tag = format!("cannot-{missing}");
        let u = user(&tag);
        abroad(&u, &tag, missing);
        // Nothing long is left to name once the trips are gone.
        if missing != "trips" {
            let mut a = D::read_answers(&D::answers_file(&u)).unwrap();
            a.insert("trips".into(), json!([]));
            D::write_answers(&D::answers_file(&u), &a).unwrap();
        }
        let out = run(&u, &["police"]).unwrap().0;
        assert!(
            out.contains("cannot tell") && out.contains(missing),
            "{missing}: {out}"
        );
        assert!(
            !out.contains("no police certificate needed"),
            "{missing}: {out}"
        );
    }
}

#[test]
fn a_presence_answer_that_cannot_be_worked_out_is_said() {
    for (tag, key, value) in [
        ("presence-nosign", "sign_date", None),
        ("presence-badsign", "sign_date", Some("9999-12-31")),
        ("presence-nopr", "pr_date", None),
        ("presence-badpr", "pr_date", Some("0001-01-01")),
        ("presence-notrips", "trips", None),
    ] {
        let u = user(tag);
        let mut a = base();
        match value {
            Some(v) => a.insert(key.into(), json!(v)),
            None => a.remove(key),
        };
        D::write_answers(&D::answers_file(&u), &a).unwrap();
        for command in ["status", "show"] {
            let out = run(&u, &[command]).unwrap().0;
            assert!(
                out.contains("cannot tell if you have enough days") && out.contains(key),
                "{tag} {command}: {out}"
            );
        }
        let out = answers_of(&u);
        let line = lines(&out, "WARN presence").join("");
        assert!(line.contains(key), "{tag}: {out}");
    }
}

#[test]
fn every_check_that_needs_the_sign_day_says_when_it_cannot_tell() {
    for (tag, value) in [
        ("window-nosign", None),
        ("window-badsign", Some("9999-12-31")),
    ] {
        let u = user(tag);
        let mut a = base();
        match value {
            Some(v) => a.insert("sign_date".into(), json!(v)),
            None => a.remove("sign_date"),
        };
        D::write_answers(&D::answers_file(&u), &a).unwrap();
        let status = run(&u, &["status"]).unwrap().0;
        let answers = answers_of(&u);
        for key in [
            "birth_date",
            "addresses",
            "activities",
            "taxes",
            "passports",
        ] {
            assert!(a.contains_key(key), "the draft has no {key}");
            let row = status
                .lines()
                .find(|l| l.split_whitespace().nth(1) == Some(key))
                .unwrap_or_default();
            assert!(
                row.contains("cannot tell") && row.contains("sign_date"),
                "{tag} status {key}: {status}"
            );
            let id = if key == "birth_date" { "age" } else { key };
            let line = lines(&answers, &format!("WARN {id}")).join("");
            assert!(
                line.contains("cannot tell") && line.contains("sign_date"),
                "{tag} answers {key}: {answers}"
            );
        }
    }
}

#[test]
fn a_put_of_a_year_that_cannot_be_says_so_at_once() {
    let u = user("put-year");
    let said = put_text(&u, "put-year", "sign_date = \"9999-12-31\"\n");
    assert!(
        said.contains("warning: sign_date") && said.contains("1900 to 2100"),
        "{said}"
    );
    let said = put_text(
        &u,
        "put-year",
        "[[trips]]\nleft = \"2025-01-01\"\nreturned = \"2205-01-09\"\ncountry = \"Mexico\"\n",
    );
    assert!(said.contains("warning: trips"), "{said}");
    let said = put_text(&u, "put-year", "sign_date = \"2028-01-01\"\n");
    assert!(!said.contains("1900 to 2100"), "{said}");
    // A day that no calendar has.
    for typed in [
        "sign_date = \"2025-13-01\"\n",
        "sign_date = \"next June\"\n",
        "[[trips]]\nleft = \"2025-02-30\"\nreturned = \"2025-03-09\"\ncountry = \"Mexico\"\n",
        "[[addresses]]\nfrom = \"2025-08\"\nto = \"present\"\ncountry = \"Canada\"\n",
    ] {
        let said = put_text(&u, "put-year", typed);
        assert!(
            said.contains("is not a day from 1900 to 2100"),
            "{typed}: {said}"
        );
    }
}

#[test]
fn a_collected_sign_day_that_cannot_be_never_writes_none_needed() {
    let mut a = base();
    a.insert("sign_date".into(), json!("9999-12-31"));
    a.remove("police_certificates");
    let out = C::derive(&a, &[], TODAY, &[0xab; 32]);
    assert_ne!(out.get("police_certificates"), Some(&json!([])));
}

#[test]
fn two_earlier_separate_stays_in_one_country_do_not_hide_a_later_long_one() {
    let mut a = base();
    a.insert(
        "trips".into(),
        json!([
            {"left": "2027-01-01", "returned": "2027-02-01", "country": "Mexico"},
            {"left": "2028-01-01", "returned": "2028-04-15", "country": "Mexico"},
            {"left": "2028-04-16", "returned": "2028-08-01", "country": "Mexico"}]),
    );
    let findings = bad(&a);
    assert!(
        findings
            .iter()
            .any(|f| f.starts_with("FAIL police") && f.contains("Mexico")),
        "{findings:?}"
    );
}

// ── one gate: a row that cannot be used ──────────────────────────────────────

/// A draft that is ready: two trips (one with a stay in it), a visit before PR, and homes
/// in and outside Canada.
fn ready_draft() -> A::Answers {
    let mut a = base();
    at(&mut a, "trips")[0]["stays"] =
        json!([{"country": "Freedonia", "from": "2026-07-01", "to": "2026-07-20"}]);
    a.insert(
        "temp_periods".into(),
        json!([{"from": "2023-10-01", "to": "2023-11-01", "status": "visitor"}]),
    );
    at(&mut a, "addresses").as_array_mut().unwrap().push(
        json!({"from": "2022-01-01", "to": "2023-08-31", "address": "2 Test Road", "city": "Ciudad", "country": "Mexico"}),
    );
    a
}

/// Every command that reads the draft, with what it prints.
fn all_said(u: &Path, a: &A::Answers) -> Vec<(&'static str, String)> {
    D::write_answers(&D::answers_file(u), a).unwrap();
    let mut said = every_command(u);
    said.push(("put", put_text(u, "gate", "representative = false\n")));
    // The version `put` kept is the draft as it was.
    let versions = run(u, &["restore"]).map(|x| x.0).unwrap_or_else(|e| e);
    let last = versions.split_whitespace().rfind(|w| w.ends_with(".sqv"));
    if let Some(v) = last {
        said.push(("restore", run(u, &["restore", v]).unwrap().0));
    }
    let mut b = a.clone();
    b.remove("sign_date");
    let day = C::derive(&b, &[], TODAY, &[0xab; 32]);
    let day = day.get("sign_date").and_then(Value::as_str).unwrap_or("");
    said.push(("collect", format!("derived sign day: {day}")));
    said
}

/// What a count of days says when it names a total or a sign day.
const COUNTED: &[&str] = &[
    "days in Canada in the 5 years",
    "days in Canada (",
    " short of ",
    "earliest sign day",
    "first day with enough days",
    "first day would be",
    "too early",
    "OK   presence",
    "derived sign day: 2",
];

#[test]
fn one_fault_in_one_row_is_one_thing_to_fix_and_no_count() {
    let u = user("gate");
    let good = ready_draft();
    let out = all_said(&u, &good);
    let answers = &out.iter().find(|x| x.0 == "answers").unwrap().1;
    assert!(
        answers.contains("ready: yes (0 to fix, 0 to answer)"),
        "{answers}"
    );
    // The table would be empty if the good draft named no count at all.
    assert!(
        out.iter().any(|x| x.1.contains("days in Canada (")),
        "{out:?}"
    );
    assert!(
        out.iter().any(|x| x.1.contains("derived sign day: 2")),
        "{out:?}"
    );
    assert!(
        out.iter()
            .any(|x| x.1.contains("no police certificate needed")),
        "{out:?}"
    );

    // (kind, list, row, field of the first day, field of the last day). The first two homes
    // of the draft are in Canada and the third one is abroad.
    let kinds = [
        ("trip", "trips", 0, "left", "returned"),
        ("temporary period", "temp_periods", 0, "from", "to"),
        ("stay", "trips", 0, "from", "to"),
        ("home in Canada", "addresses", 0, "from", "to"),
        ("home abroad", "addresses", 2, "from", "to"),
    ];
    let mut wrong = vec![];
    for (kind, list, row, first, last) in kinds {
        let mut faults = vec![
            ("no date", first, json!(null)),
            ("2026-13-01", last, json!("2026-13-01")),
            ("year 0026", first, json!("0026-07-01")),
            ("year 2205", last, json!("2205-07-20")),
            ("reversed", last, json!("2020-01-01")),
            ("no end", last, json!(null)),
            ("blank country", "country", json!("  ")),
        ];
        // A visit before PR is in Canada: it has no country.
        if kind == "temporary period" {
            faults.retain(|f| f.1 != "country");
        }
        faults.push(("no list", "", json!("Mexico")));
        for (fault, field, value) in faults {
            let mut a = good.clone();
            let name = format!("{fault} in a {kind}");
            let at_row = match kind {
                "stay" => "`trips` row 1 stay 1".to_string(),
                _ => format!("`{list}` row {}", row + 1),
            };
            let expect = if field.is_empty() {
                if kind == "stay" {
                    at(&mut a, "trips")[0]["stays"] = value;
                    "`trips` row 1: `stays` is not a list".to_string()
                } else {
                    a.insert(list.into(), value);
                    format!("`{list}` is not a list")
                }
            } else {
                let rows = at(&mut a, list);
                match kind {
                    "stay" => rows[0]["stays"][0][field] = value,
                    _ => rows[row][field] = value,
                }
                format!("{at_row}: `{field}`")
            };
            let out = all_said(&u, &a);
            let answers = &out.iter().find(|x| x.0 == "answers").unwrap().1;
            // A home abroad with no end day is lived in still, so its certificate is a second
            // thing to do, and a true one.
            let todo = if kind == "home abroad" && fault == "no end" {
                2
            } else {
                1
            };
            if !answers.contains(&format!("ready: no ({todo} to fix, 0 to answer)")) {
                wrong.push(format!("{name}: not one thing to fix\n{answers}"));
            }
            if !lines(answers, &format!("FAIL {list}"))
                .join("")
                .contains(&expect)
            {
                wrong.push(format!("{name}: no FAIL {list} with {expect}"));
            }
            let status = &out.iter().find(|x| x.0 == "status").unwrap().1;
            let done = status.lines().any(|l| {
                let mut w = l.split_whitespace();
                w.next() == Some("done") && w.next() == Some(list)
            });
            if done {
                wrong.push(format!("{name}: status shows {list} done"));
            }
            // A home and a stay are no part of the day count, and a blank country changes no
            // day in it, so a total can stand beside those.
            let home = kind.starts_with("home");
            let counts = home || kind == "stay" || (kind == "trip" && field == "country");
            // These can truly need no certificate: a visit in Canada, a home in Canada, and
            // a home with no end day, which is lived in still.
            let police = kind != "temporary period"
                && !(kind == "home in Canada" && field != "country" && !field.is_empty())
                && !(kind == "home abroad" && fault == "no end");
            for (command, said) in &out {
                if !counts {
                    for c in COUNTED.iter().filter(|c| said.contains(*c)) {
                        wrong.push(format!("{name}: {command} says {c:?}"));
                    }
                }
                if police
                    && (said.contains("no police certificate needed")
                        || said.contains("None needed"))
                {
                    wrong.push(format!("{name}: {command} says none needed"));
                }
                if said.contains("ready: yes") {
                    wrong.push(format!("{name}: {command} says ready"));
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} wrong:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// The review's first example: a total and a first day from the rows that were left.
#[test]
fn a_broken_return_day_gives_no_total_and_no_first_sign_day() {
    for ret in ["2025-08-01", "2026-01-01"] {
        let mut a = base();
        a.insert("pr_date".into(), json!("2024-02-01"));
        a.insert("sign_date".into(), json!("2027-03-01"));
        a.insert(
            "trips".into(),
            json!([
                {"left": "2025-01-01", "returned": ret, "country": "Mexico"},
                {"left": "2025-09-01", "returned": "2026-13-01", "country": "Japan"}]),
        );
        let u = user("broken-return");
        let out = all_said(&u, &a);
        for (command, said) in &out {
            for c in COUNTED {
                assert!(!said.contains(c), "{ret} {command}: {said}");
            }
        }
    }
}

/// A day field is known by its name, never by the look of the text.
#[test]
fn put_warns_on_a_day_field_only() {
    let u = user("put-field");
    let said = put_text(
        &u,
        "put-field",
        "[[addresses]]\nfrom = \"2025-01-01\"\nto = \"present\"\naddress = \"1203-150 Example Street\"\ncity = \"Toronto\"\ncountry = \"Canada\"\n\n[[activities]]\nfrom = \"2025-01-01\"\nto = \"present\"\nwhat = \"2020-99 Survey\"\norganization = \"2020-2021 Project\"\ncity = \"Toronto\"\ncountry = \"Canada\"\n",
    );
    assert!(!said.contains("warning"), "{said}");
    for typed in [
        "[[trips]]\nleft = \"June 2025\"\nreturned = \"2025-07-01\"\ncountry = \"Mexico\"\n",
        "[[temp_periods]]\nfrom = \"2025-01-01\"\nto = \"later\"\n",
        "[[trips]]\nleft = \"2025-06-01\"\nreturned = \"present\"\ncountry = \"Mexico\"\n",
    ] {
        let said = put_text(&u, "put-field", typed);
        assert!(
            said.contains("is not a day from 1900 to 2100"),
            "{typed}: {said}"
        );
    }
}

// ── one gate: nothing from an earlier count speaks after a refusal ───────────

/// A draft as a `collect` leaves it: the sign day and the empty certificate list worked out.
fn with_derived_day(a: &A::Answers) -> A::Answers {
    let mut b = a.clone();
    b.remove("sign_date");
    let key = [0xab; 32];
    let day = C::derive(&b, &[], TODAY, &key);
    D::merge(&b, &day, "derived", Some(TODAY), &key).0
}

fn toml_of(list: &str, rows: &Value) -> String {
    let mut out = String::new();
    for row in rows.as_array().unwrap() {
        out.push_str(&format!("[[{list}]]\n"));
        for (k, v) in row.as_object().unwrap() {
            if !v.is_array() {
                out.push_str(&format!("{k} = {v}\n"));
            }
        }
    }
    out
}

/// The four commands whose whole output is compared after a repair.
fn shown(u: &Path) -> Vec<(&'static str, String)> {
    let out = |verb: &str| run(u, &[verb]).unwrap().0;
    vec![
        ("police", out("police")),
        ("answers", answers_of(u)),
        ("status", out("status")),
        ("show", out("show")),
    ]
}

/// What in the output still reads as done, OK, "not needed" or a day. `owners` is the sign
/// day the owner typed, which stays.
fn stale(said: &[(&'static str, String)], counted: bool, owners: bool) -> Vec<String> {
    let mut wrong = vec![];
    for (command, out) in said {
        let mut bad: Vec<&str> = vec![
            "no police certificate needed",
            "None needed",
            "police_certificates = []",
            "ready: yes",
        ];
        if !counted {
            bad.extend(COUNTED);
            if !owners {
                bad.push("sign_date = \"");
            }
        }
        for b in bad.into_iter().filter(|b| out.contains(b)) {
            wrong.push(format!("{command} says {b:?}"));
        }
        for line in out.lines().filter(|_| *command == "status") {
            let w: Vec<&str> = line.split_whitespace().collect();
            let done = |id| w.first() == Some(&"done") && w.get(1) == Some(&id);
            if done("police_certificates") || (!counted && !owners && done("sign_date")) {
                wrong.push(format!("status says {line:?}"));
            }
        }
    }
    wrong
}

#[test]
fn nothing_from_an_earlier_count_is_said_after_a_refusal() {
    // No certificate list of the owner's own: an owner's answer stays.
    let mut clean = ready_draft();
    clean.remove("police_certificates");
    // A home abroad too short to need a certificate, so the worked-out list is empty.
    at(&mut clean, "addresses")[2]["from"] = json!("2023-06-01");
    let states = [
        ("clean", {
            let mut a = clean.clone();
            a.remove("sign_date");
            a
        }),
        ("derived", with_derived_day(&clean)),
        ("owner", clean.clone()),
    ];
    assert!(
        states[1].1.contains_key("police_certificates"),
        "{:?}",
        states[1].1.get("police_certificates")
    );
    // (name, list, row, field, value, the day count still works)
    let faults = [
        ("return", "trips", 0, "returned", json!("2025-13-01"), false),
        (
            "reversed",
            "trips",
            0,
            "returned",
            json!("2020-01-01"),
            false,
        ),
        (
            "visit",
            "temp_periods",
            0,
            "from",
            json!("0026-07-01"),
            false,
        ),
        ("home abroad", "addresses", 2, "country", json!("  "), true),
    ];
    let u = user("earlier");
    let file = D::answers_file(&u);
    let mut wrong = vec![];
    for (state, start) in &states {
        for (fault, list, row, field, value, counted) in &faults {
            let mut broken = start.clone();
            at(&mut broken, list)[*row][*field] = value.clone();
            for way in ["put", "restore", "saved"] {
                let name = format!("{state}, {fault}, by {way}");
                D::write_answers(&file, start).unwrap();
                match way {
                    "put" => {
                        put_text(&u, "earlier", &toml_of(list, &broken[*list]));
                    }
                    "restore" => {
                        D::write_answers(&file, &broken).unwrap();
                        put_text(&u, "earlier", "representative = false\n");
                        let versions = run(&u, &["versions"]).unwrap().0;
                        let last = versions
                            .split_whitespace()
                            .rfind(|w| w.ends_with(".sqv"))
                            .unwrap();
                        D::write_answers(&file, start).unwrap();
                        let said = run(&u, &["restore", last]).unwrap().0;
                        for s in stale(&[("restore", said)], *counted, *state == "owner") {
                            wrong.push(format!("{name}: {s}"));
                        }
                    }
                    _ => D::write_answers(&file, &broken).unwrap(),
                }
                for s in stale(&every_command(&u), *counted, *state == "owner") {
                    wrong.push(format!("{name}: {s}"));
                }
                // A visit is not a stay abroad: beside the owner's sign day the police
                // check still reads every row it needs, so "none needed" is fresh.
                if *state == "owner" && *fault == "visit" {
                    let fresh = ["no police certificate needed", "None needed"];
                    wrong
                        .retain(|w| !(w.starts_with(&name) && fresh.iter().any(|f| w.contains(f))));
                }
                // The repair, and the same `put` on a draft that never had the fault.
                let good = toml_of(list, &start[*list]);
                put_text(&u, "earlier", &good);
                let repaired = shown(&u);
                D::write_answers(&file, start).unwrap();
                put_text(&u, "earlier", &good);
                let never = shown(&u);
                for (a, b) in repaired.iter().zip(&never) {
                    if a.1 != b.1 {
                        wrong.push(format!(
                            "{name}: after the repair {} differs\n{}\n--- never broken\n{}",
                            a.0, a.1, b.1
                        ));
                    }
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} wrong:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// After the repair, the whole draft and every command are as before the fault: with a
/// derived or an owner's sign day beside a derived empty police list, and with a collect
/// of another kind before or after the fault.
#[test]
fn after_the_repair_the_draft_is_as_before_the_fault() {
    let mut clean = ready_draft();
    clean.remove("police_certificates");
    at(&mut clean, "addresses")[2]["from"] = json!("2023-06-01");
    let u = user("as-before");
    let file = D::answers_file(&u);
    let others = [
        (
            "linkedin",
            "Email Addresses.csv",
            "Email Address,Primary\nanna@example.com,Yes\n",
        ),
        (
            "leases",
            "leases.csv",
            "from,to,address,city,country,postal_code\n2023-09-01,2027-04-30,9 Sample Avenue,Toronto,Canada,A1A 1B1\n",
        ),
        (
            "cra",
            "cra-tax-returns.txt",
            "CRA My Account - Tax returns (synthetic)\n2024 Assessed\n2025 Assessed\n",
        ),
    ];
    let collect = |kind: &str, name: &str, text: &str| {
        let f = env().join(format!("as-before-{name}"));
        std::fs::write(&f, text).unwrap();
        run(
            &u,
            &["collect", kind, f.to_str().unwrap(), "--today", TODAY],
        )
        .unwrap();
    };
    let trips = toml_of("trips", &clean["trips"]);
    let mut broken = clean["trips"].clone();
    broken[0]["returned"] = json!("2025-13-01");
    let (left, back) = (&clean["trips"][0]["left"], &clean["trips"][0]["returned"]);
    let (left, back) = (left.as_str().unwrap(), back.as_str().unwrap());
    let reversed = format!(
        "start,end,city,country\n{left},{back},City,Freedonia\n{back},{left},City,Freedonia\n"
    );
    let mut wrong = vec![];
    for state in ["derived", "owner day"] {
        for (kind, name, text) in others {
            for order in ["no collect", "fault first", "collect first", "nomads fault"] {
                let tag = format!("{state}, {kind}, {order}");
                let mut start = clean.clone();
                start.remove("sign_date");
                D::write_answers(&file, &start).unwrap();
                if state == "owner day" {
                    let day = format!("sign_date = {}\n", clean["sign_date"]);
                    put_text(&u, "as-before", &day);
                }
                collect(kind, name, text);
                put_text(&u, "as-before", &trips);
                let draft = D::read_answers(&file).unwrap();
                assert_eq!(
                    draft.get("police_certificates"),
                    Some(&json!([])),
                    "{tag}: {draft:?}"
                );
                let before = every_command(&u);
                match order {
                    "nomads fault" => collect("nomads", "nomads.csv", &reversed),
                    _ => {
                        if order == "collect first" {
                            collect(kind, name, text);
                        }
                        put_text(&u, "as-before", &toml_of("trips", &broken));
                    }
                }
                let gone = D::read_answers(&file).unwrap();
                assert!(!gone.contains_key("police_certificates"), "{tag}: {gone:?}");
                if order == "fault first" || order == "nomads fault" {
                    collect(kind, name, text);
                }
                put_text(&u, "as-before", &trips);
                let (mut draft, mut after) = (draft.clone(), D::read_answers(&file).unwrap());
                for d in [&mut draft, &mut after] {
                    // A mark is salted, so only the fields that have one are compared.
                    let marked = d["_marks"].as_object().unwrap().keys().cloned();
                    let marked = json!(marked.collect::<Vec<_>>());
                    d.insert("_marks".into(), marked);
                    // The record of the nomads file that was read stays.
                    if order == "nomads fault" {
                        for k in ["_seen", "_settled", "_settled_rows"] {
                            d.remove(k);
                        }
                    }
                }
                for k in draft
                    .keys()
                    .chain(after.keys().filter(|k| !draft.contains_key(*k)))
                {
                    if draft.get(k) != after.get(k) {
                        let (was, is) = (draft.get(k), after.get(k));
                        wrong.push(format!("{tag}: draft {k}: {was:?} -> {is:?}"));
                    }
                }
                for (a, b) in every_command(&u).iter().zip(&before) {
                    if a.1 != b.1 {
                        wrong.push(format!("{tag}: {} differs", a.0));
                    }
                }
            }
        }
    }
    // A home broken before the list was ever worked out, with a day count that still
    // works: the repair still gives the list.
    let mut start = clean.clone();
    at(&mut start, "addresses")[2]["country"] = json!("  ");
    D::write_answers(&file, &start).unwrap();
    let (kind, name, text) = others[0];
    collect(kind, name, text);
    let none = D::read_answers(&file).unwrap();
    assert!(!none.contains_key("police_certificates"), "{none:?}");
    put_text(&u, "as-before", &toml_of("addresses", &clean["addresses"]));
    let got = D::read_answers(&file).unwrap();
    assert_eq!(got.get("police_certificates"), Some(&json!([])), "{got:?}");
    assert!(
        wrong.is_empty(),
        "{} wrong:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// The review's second example: a derived sign day after a row breaks.
#[test]
fn a_derived_sign_day_goes_when_a_row_breaks_and_comes_back_when_it_is_right() {
    let u = user("derived-goes");
    put_pr(&u, "derived-goes", "2024-02-01");
    put_as(&u, "derived-goes", &SHARED);
    let day = sign_day_of(&u);
    let with_return = |ret: &str| {
        put_text(
            &u,
            "derived-goes",
            &format!(
                "[[trips]]\nleft = \"2025-03-01\"\nreturned = \"2025-03-10\"\ncountry = \"France\"\n[[trips]]\nleft = \"2025-03-10\"\nreturned = \"{ret}\"\ncountry = \"France\"\n"
            ),
        )
    };
    let said = with_return("2025-13-01");
    assert_eq!(
        lines(&said, "the worked-out sign day was taken away:").len(),
        1,
        "{said}"
    );
    for (command, out) in every_command(&u) {
        assert!(!out.contains(&day), "{command}: {out}");
        assert!(!out.contains("done sign_date"), "{command}: {out}");
    }
    with_return("2025-03-20");
    assert_eq!(sign_day_of(&u), day);
}

/// The review's third example: a stay that was not read never gives an OK count.
#[test]
fn a_nomads_row_that_was_dropped_gives_no_ok_and_no_sign_day() {
    let head = "Arrival date,Departure date,City,Country\n";
    let good = "2023-01-05,2023-06-01,Toronto,Canada\n";
    let last = "2023-09-01,present,Toronto,Canada\n";
    let bad = "2023-07-10,2023-07-01,Paris,France\n2023-08-01,2023-08-20,Rome,\n";
    for way in ["put", "collect"] {
        let tag = format!("dropped-{way}");
        let u = user(&tag);
        put_pr(&u, &tag, "2023-01-05");
        collect_on(
            &u,
            &tag,
            &format!("{good}{bad}{last}").replace(head, ""),
            TODAY,
        );
        let out = answers_of(&u);
        assert!(!out.contains("OK   presence"), "{out}");
        assert!(out.contains("ready: no"), "{out}");
        assert!(out.contains("cannot tell if you have enough days"), "{out}");
        let a = D::read_answers(&D::answers_file(&u)).unwrap();
        assert!(!a.contains_key("sign_date"), "{a:?}");
        assert_eq!(
            stale(&every_command(&u), false, false),
            Vec::<String>::new()
        );
        // Both ways out that the message names.
        if way == "put" {
            put_text(
                &u,
                &tag,
                "[[trips]]\nleft = \"2023-07-01\"\nreturned = \"2023-07-10\"\ncountry = \"France\"\n",
            );
        } else {
            let fixed = "2023-07-01,2023-07-10,Paris,France\n2023-08-01,2023-08-20,Rome,Italy\n";
            collect_on(&u, &tag, &format!("{good}{fixed}{last}"), TODAY);
        }
        let out = answers_of(&u);
        assert!(out.contains("OK   presence"), "{way}: {out}");
        assert!(sign_day_of(&u).starts_with("20"));
    }
}

/// A day a clean collect worked out goes when a later collect drops a row, and a restore of
/// the older draft does not bring it back while that row is still not read.
#[test]
fn a_derived_sign_day_goes_with_a_dropped_row_and_a_restore_keeps_it_gone() {
    let good = "2023-01-05,2023-06-01,Toronto,Canada\n2023-09-01,present,Toronto,Canada\n";
    let fixed = "2023-07-01,2023-07-10,Paris,France\n";
    let bad = "2023-07-10,2023-07-01,Paris,France\n";
    let u = user("derived-dropped");
    put_pr(&u, "derived-dropped", "2023-01-05");
    collect_on(&u, "derived-dropped", &format!("{good}{fixed}"), TODAY);
    let day = sign_day_of(&u);
    collect_on(&u, "derived-dropped", &format!("{good}{bad}"), TODAY);
    assert_eq!(
        stale(&every_command(&u), false, false),
        Vec::<String>::new()
    );
    let versions = run(&u, &["versions"]).unwrap().0;
    let last = versions
        .split_whitespace()
        .rfind(|w| w.ends_with(".sqv"))
        .unwrap();
    let said = run(&u, &["restore", last]).unwrap().0;
    assert_eq!(
        stale(&[("restore", said)], false, false),
        Vec::<String>::new()
    );
    assert_eq!(
        stale(&every_command(&u), false, false),
        Vec::<String>::new()
    );
    // The corrected row was read before, so only a `put` clears the dropped one.
    put_trips(
        &u,
        "derived-dropped",
        &[("2023-07-01", "2023-07-10")],
        TODAY,
    );
    assert_eq!(sign_day_of(&u), day);
}

/// A home a lease file gave and nobody answered can be the one abroad. A job row is not
/// a place the police check or the day count reads.
#[test]
fn a_home_not_read_blocks_the_police_check_and_a_job_blocks_neither() {
    let mut a = ready_draft();
    let police = |a: &A::Answers| A::police_countries(a).unknown;
    assert!(police(&a).is_none());
    a.insert(
        "_files".into(),
        json!({"put": {}, "older": {}, "read": [{"kind": "linkedin", "path": "Positions.csv", "rows": [],
            "unread": [{"note": "Positions.csv row 2", "id": "a"}]}]}),
    );
    assert!(police(&a).is_none());
    assert!(A::presence_unknown(&a).is_none());
    a.insert(
        "_files".into(),
        json!({"put": {}, "older": {}, "read": [{"kind": "leases", "path": "lease.pdf", "rows": [],
            "unread": [{"note": "lease.pdf (no address)", "id": "b"}]}]}),
    );
    assert!(police(&a).is_some_and(|w| w.contains("lease.pdf")));
    assert!(A::presence_unknown(&a).is_none());

    // A travel row a collect dropped stops the police check, the gate and the sign day.
    a.remove("_files");
    a.insert("_unread".into(), json!([{"note": "nomads.csv row 4"}]));
    a.remove("sign_date");
    assert!(police(&a).is_some_and(|w| w.contains("nomads rows not read")));
    assert!(A::presence_unknown(&a).is_some_and(|w| w.contains("nomads rows not read")));
    assert!(C::derive(&a, &[], TODAY, &[0xab; 32])["sign_date"].is_null());
}

/// A bad `pr_date` takes the worked-out sign day. The request to work it out again stays in
/// the draft until the `put` that repairs the date.
#[test]
fn a_bad_pr_date_takes_the_sign_day_and_its_repair_gives_it_back() {
    let mut start = ready_draft();
    // The tool held the sign day back: the next `put` works it out.
    start.remove("sign_date");
    start.insert("_taken".into(), true.into());
    let u = user("bad-pr-date");
    let file = D::answers_file(&u);
    D::write_answers(&file, &start).unwrap();
    put_text(&u, "bad-pr-date", &toml_of("trips", &start["trips"]));
    let before = D::read_answers(&file).unwrap();
    assert!(before.contains_key("sign_date"), "{before:?}");
    let good = format!("pr_date = {}\n", before["pr_date"]);
    put_text(&u, "bad-pr-date", "pr_date = \"2027-13-01\"\n");
    let during = D::read_answers(&file).unwrap();
    assert!(!during.contains_key("sign_date"), "{during:?}");
    put_text(&u, "bad-pr-date", &good);
    let after = D::read_answers(&file).unwrap();
    assert_eq!(after.get("sign_date"), before.get("sign_date"), "{after:?}");
}

/// A deleted draft gets the travel record back from the kept versions, also with no `restore`.
/// A damaged one stays as it is until a `restore`, which other tests cover.
#[test]
fn a_collect_over_a_lost_draft_keeps_the_travel_record() {
    let tag = "lost-travel";
    let lima = "2025-03-01,2025-09-01,Lima,Peru\n";
    let (u, _) = collect_nomads(tag, &format!("{HEAD}{OSLO}{lima}"));
    put_trips(&u, tag, &[("2024-02-01", "2024-02-10")], TODAY);
    put_trips(&u, tag, &[("2024-02-01", "2024-02-10")], TODAY);
    std::fs::remove_file(D::answers_file(&u)).unwrap();
    let out = recollect(&u, tag, &format!("{HEAD}{OSLO}"));
    assert!(
        trip_fails(&out).contains("2025-03-01 to 2025-09-01"),
        "{out}"
    );
}
