//! Judges for the Canadian citizenship application (ported from sidequest
//! `citizenship-answers.ts`). The owner keeps every answer in one sealed file;
//! Claude guides the owner through the IRCC form. Two judges:
//!   `judge_answers`: is every answer there, well formed and within the rules?
//!   `judge_screen`:  does what the owner typed on a form screen match?
//! Both are pure: same input, same verdict. They never print a value.

use super::collect::{self as c, trips_from_stays};
use crate::paperwork::facts::{
    self, CHECKLIST_AS_OF, CHECKLIST_PAGE, CHECKLIST_REVIEW_BY, CHECKLIST_VERSION,
};
use crate::paperwork::store::{self, Period, ProcessState, Trip, real_year};
use chrono::{Datelike, Duration, Months, NaiveDate};
use regex::Regex;
use serde::Serialize;
use serde_json::{Map, Value};
use std::fmt::Write as _;

/// The answers, as parsed from the TOML draft. Keys are the `QUESTIONS` ids,
/// plus `_sources`, `_marks`, `_collected` and `_proofs`.
pub type Answers = Map<String, Value>;

// Official rules (CIT 0002; the paperwork facts hold the sources).
pub const WINDOW_YEARS: i32 = 5;
pub const POLICE_DAYS: i64 = 183;
pub const POLICE_YEARS: i32 = 4;
pub const AGE_MIN: i32 = 18;
pub const AGE_MAX: i32 = 54;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Finding {
    pub id: String,
    pub level: &'static str, // OK, WARN, FAIL, ASK
    pub msg: String,
}

pub const MARITAL: &[&str] = &[
    "single",
    "married",
    "common-law",
    "divorced",
    "separated",
    "widowed",
    "annulled",
];
pub const LANGUAGE_PROOF: &[&str] = &[
    "diploma",
    "transcript",
    "celpip",
    "celpip-ls",
    "ielts",
    "pte-core",
    "tef",
    "tcf",
    "linc",
    "clic",
    "provincial",
    "none",
];
/// With a PR card, the other ID must come from a Canadian government.
pub const CANADIAN_GOV_IDS: &[&str] = &[
    "drivers-licence",
    "health-card",
    "provincial-photo-id",
    "other-canadian-government",
];
pub fn id_kinds() -> Vec<&'static str> {
    let mut v = vec!["pr-card"];
    v.extend_from_slice(CANADIAN_GOV_IDS);
    v.extend_from_slice(&["foreign-passport", "foreign-id"]);
    v
}

const BOOL_KEYS: &[&str] = &[
    "name_changed_since_pr",
    "prohibitions_none",
    "representative",
    "consent_mp",
    "consent_electors",
];

/// The questions, one per answer. Missing ones are the owner's batch.
pub fn questions() -> Vec<(&'static str, String)> {
    let q = |k: &'static str, s: &str| (k, s.to_string());
    vec![
        q(
            "method",
            "Will you apply online or on paper? (most people apply online)",
        ),
        q("service_language", "English or French for IRCC's service?"),
        q(
            "accommodation",
            "Do you need an accommodation (wheelchair access, interpreter, large print)? Write none if not",
        ),
        q(
            "uci",
            "Your UCI (client ID, 8 or 10 digits): next to the photo on your PR card, or top right on your Confirmation of PR",
        ),
        q(
            "name",
            "Your family and given names, exactly as on your PR card or Confirmation of PR",
        ),
        q(
            "other_names",
            "Every other name you have used (birth name, name before marriage, nicknames); an empty list if none",
        ),
        q(
            "name_changed_since_pr",
            "Did you legally change your name since you became a PR? (yes or no)",
        ),
        (
            "marital_status",
            format!("Your marital status today ({})", MARITAL.join(", ")),
        ),
        q("birth_date", "Your date of birth (YYYY-MM-DD)"),
        q(
            "pr_date",
            "The day you became a permanent resident (YYYY-MM-DD, on your Confirmation of PR)",
        ),
        q(
            "sign_date",
            "The day you plan to sign and submit (YYYY-MM-DD)",
        ),
        q(
            "contact",
            "Your home address in Canada, postal code, phone with country code, and email",
        ),
        q(
            "temp_periods",
            "Time in Canada before PR as a visitor, student, worker or protected person: from, to, status; an empty list if none",
        ),
        q(
            "trips",
            "Every trip outside Canada in the 5 years before you sign: day you left, day you came back, country; an empty list if none",
        ),
        q(
            "addresses",
            "Every address in the 5 years before you sign, inside and outside Canada: from, to (or present), street address, city, country, postal code; no gaps",
        ),
        q(
            "activities",
            "Everything you did in the 5 years: from, to (or present), what (work, study, language class, unemployed, caregiver...), employer or school, city, country; no gaps",
        ),
        q(
            "taxes",
            "Your SIN, and for each of the 5 tax years before you sign: did you have to file, did you file (from your CRA account); and may the CRA share your tax details with IRCC?",
        ),
        q(
            "other_status",
            "Each other country where you held citizenship, PR, or student, worker or refugee status, and which status",
        ),
        q(
            "passports",
            "Every passport or travel document you held in the 5 years: number, country, issue date, expiry date",
        ),
        (
            "ids",
            format!(
                "Which two IDs you will copy (kinds: {})",
                id_kinds().join(", ")
            ),
        ),
        (
            "language_proof",
            format!(
                "Your proof of English or French ({})",
                LANGUAGE_PROOF.join(", ")
            ),
        ),
        q(
            "prohibitions_none",
            "After reading the official list of situations that prevent citizenship: does none apply to you? (yes, or no and talk to a lawyer)",
        ),
        q(
            "representative",
            "Will a person, firm or organization help you fill in the application or act for you? (yes or no)",
        ),
        q(
            "police_certificates",
            "Police certificates you have: country and the day it was issued; an empty list if none",
        ),
        q(
            "certificate",
            "Paper or electronic citizenship certificate?",
        ),
        q(
            "consent_mp",
            "May IRCC share your name and address with your federal MP for a congratulations letter? (yes or no)",
        ),
        q(
            "consent_electors",
            "May IRCC add you to the National Register of Electors? (yes or no)",
        ),
        q("city", "The city you will apply from"),
    ]
}

// ---- small helpers shared by the citizenship modules ----

pub fn parse_day(s: &str) -> Option<NaiveDate> {
    let b = s.as_bytes();
    let shape = b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit());
    if !shape {
        return None;
    }
    NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()
}
pub fn is_day(s: &str) -> bool {
    parse_day(s).is_some()
}
/// The value as a valid day string.
pub fn vday(v: Option<&Value>) -> Option<&str> {
    v.and_then(Value::as_str).filter(|s| is_day(s))
}
/// The sign day, if it is one that can be. Nothing is computed from 9999-12-31.
fn sign_of(a: &Answers) -> Option<&str> {
    vday(get(a, "sign_date")).filter(|s| parse_day(s).is_some_and(real_year))
}
pub fn iso(d: NaiveDate) -> String {
    d.format("%Y-%m-%d").to_string()
}
fn d(s: &str) -> NaiveDate {
    parse_day(s).unwrap_or_default()
}
pub fn minus_months(s: &str, m: u32) -> String {
    iso(d(s).checked_sub_months(Months::new(m)).unwrap_or_default())
}
pub fn plus_days(s: &str, n: i64) -> String {
    iso(d(s) + Duration::days(n))
}
fn up_to<'a>(s: &'a str, sign: &'a str) -> &'a str {
    if s == "present" { sign } else { s }
}
/// Present and not null.
pub fn get<'a>(a: &'a Answers, k: &str) -> Option<&'a Value> {
    a.get(k).filter(|v| !v.is_null())
}
pub fn sfield<'a>(v: &'a Value, k: &str) -> Option<&'a str> {
    v.get(k).and_then(Value::as_str)
}
pub fn list<'a>(a: &'a Answers, k: &str) -> &'a [Value] {
    a.get(k)
        .and_then(Value::as_array)
        .map(|v| v.as_slice())
        .unwrap_or(&[])
}
/// JavaScript `String(x)`: the text of a value, as messages showed it.
pub fn js(v: Option<&Value>) -> String {
    match v {
        None => "undefined".into(),
        Some(Value::Null) => "null".into(),
        Some(Value::String(s)) => s.clone(),
        Some(x) => x.to_string(),
    }
}
pub fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0),
        Some(_) => true,
    }
}
fn strip(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .collect()
}
fn all_digits(s: &str, lens: &[usize]) -> bool {
    lens.contains(&s.len()) && s.bytes().all(|c| c.is_ascii_digit())
}

/// Days in [from, to] (inclusive) that the spans do not cover. `to` of a span may be "present".
pub fn gaps(spans: &[(String, String)], from: &str, to: &str, sign: &str) -> Vec<(String, String)> {
    let mut s: Vec<(String, String)> = spans
        .iter()
        .filter(|(f, t)| is_day(f) && (t == "present" || is_day(t)))
        .map(|(f, t)| (f.clone(), up_to(t, sign).to_string()))
        .collect();
    s.sort_by(|a, b| a.0.cmp(&b.0));
    let mut out = vec![];
    let mut cursor = from.to_string(); // first day not yet covered
    for (f, t) in s {
        if t < cursor {
            continue;
        }
        if f.as_str() > to {
            break; // a row after the window leaves the rest of it open
        }
        if f > cursor {
            out.push((cursor.clone(), plus_days(&f, -1)));
        }
        if t >= cursor {
            cursor = plus_days(&t, 1);
        }
        if cursor.as_str() > to {
            return out;
        }
    }
    if cursor.as_str() <= to {
        out.push((cursor, to.to_string()));
    }
    out
}

fn age_on(birth: &str, on: &str) -> i32 {
    let (b, o) = (d(birth), d(on));
    o.year() - b.year() - i32::from((o.month(), o.day()) < (b.month(), b.day()))
}
fn days(a: &str, b: &str) -> i64 {
    (d(b) - d(a)).num_days() + 1
}

#[derive(Debug, Clone)]
pub struct Presence {
    pub total: i64,
    pub needed: i64,
    pub met: bool,
    pub short_by: i64,
    pub earliest: Option<String>,
    pub earliest_with_shared: Option<String>,
    pub shared_counted: i64,
}

/// The rows of the day count, every one kept: the gate is in `store::presence`.
fn count_state(a: &Answers) -> ProcessState {
    let day = |v: Option<&Value>| match v {
        None | Some(Value::Null) => String::new(),
        Some(v) => v.as_str().map_or_else(|| v.to_string(), str::to_string),
    };
    let mut ps = ProcessState::default();
    ps.fields.insert("pr_date".into(), day(a.get("pr_date")));
    ps.trips = list(a, "trips")
        .iter()
        .map(|t| Trip {
            left: day(t.get("left")),
            returned: day(t.get("returned")),
            where_: None,
        })
        .collect();
    ps.temp_periods = list(a, "temp_periods")
        .iter()
        .map(|t| Period {
            from: day(t.get("from")),
            to: day(t.get("to")),
        })
        .collect();
    ps
}

/// The one count of a draft: the days in Canada before `sign`, or None when the answers
/// give no count. `presence_unknown` says why. The counting rule and its search for the
/// earliest sign day live in `store::presence`, which `paperwork presence` uses.
pub fn count(a: &Answers, sign: &str, today: &str) -> Option<Presence> {
    vday(get(a, "pr_date"))?;
    let no_list = |k| get(a, k).is_some_and(|v| !v.is_array());
    // A row a collect could not read may be an absence.
    if !is_day(sign) || no_list("trips") || no_list("temp_periods") || unread(a).is_some() {
        return None;
    }
    // It fails only for a sign day that is no date, which is refused above.
    let p =
        store::presence(&facts::citizenship(), &count_state(a), Some(sign), d(today)).ok()??;
    Some(Presence {
        total: p.total,
        needed: p.needed,
        // The judge goes by the official count: shared days warn and do not block.
        met: p.total >= p.needed,
        short_by: p.short_by,
        earliest: p.earliest,
        earliest_with_shared: p.earliest_with_shared,
        shared_counted: p.shared_counted,
    })
}

/// The saved trips that have usable days.
fn good_trips(a: &Answers) -> Vec<Trip> {
    let mut trips = count_state(a).trips;
    trips.retain(|t| store::row_why("left", &t.left, "returned", &t.returned).is_none());
    trips
}

/// The rows a part of the application cannot use: one entry for each, naming the row and
/// every field that is wrong.
fn bad_rows(a: &Answers) -> Vec<(&'static str, String)> {
    let mut out = vec![];
    let lists: [(&str, &str, &str, &[&str]); 4] = [
        ("trips", "left", "returned", &["country"]),
        ("temp_periods", "from", "to", &[]),
        ("addresses", "from", "to", &["address", "city", "country"]),
        ("activities", "from", "to", &["what", "city", "country"]),
    ];
    for (k, first, last, need) in lists {
        if get(a, k).is_some_and(|v| !v.is_array()) {
            out.push((k, format!("`{k}` is not a list")));
        }
        for (i, row) in list(a, k).iter().enumerate() {
            let at = format!("`{k}` row {}", i + 1);
            let open = open_end(row).filter(|_| k != "trips" && k != "temp_periods");
            out.extend(row_fault(row, first, last, open, need).map(|w| (k, format!("{at}: {w}"))));
            match row.get("stays").filter(|_| k == "trips") {
                None | Some(Value::Null) => {}
                Some(Value::Array(stays)) => {
                    for (j, s) in stays.iter().enumerate() {
                        let why = row_fault(s, "from", "to", None, &["country"]);
                        out.extend(why.map(|w| (k, format!("{at} stay {}: {w}", j + 1))));
                    }
                }
                Some(_) => out.push((k, format!("{at}: `stays` is not a list"))),
            }
        }
    }
    out
}

/// A home or a job can still go on.
fn open_end(row: &Value) -> Option<&'static str> {
    (sfield(row, "to") == Some("present")).then_some("present")
}

fn row_fault(
    row: &Value,
    first: &str,
    last: &str,
    open: Option<&str>,
    need: &[&str],
) -> Option<String> {
    let mut why: Vec<String> = span(row, first, last, open).err().into_iter().collect();
    for k in need {
        if !truthy(row.get(k)) || sfield(row, k).is_some_and(|s| s.trim().is_empty()) {
            why.push(format!("`{k}` is missing"));
        }
    }
    (!why.is_empty()).then(|| why.join(", "))
}

#[derive(Debug, Clone)]
struct Stay {
    country: String,
    from: String,
    to: String,
}

/// Why a value is no day a count can use.
pub fn day_fault(v: Option<&Value>) -> Option<&'static str> {
    match v {
        None | Some(Value::Null) => Some("is missing"),
        Some(v) => match v.as_str().and_then(parse_day) {
            None => Some("is not a date"),
            Some(d) if !real_year(d) => Some("is not a year from 1900 to 2100"),
            Some(_) => None,
        },
    }
}

/// What is wrong with a day a count needs, or None when it can be used.
fn unusable_day(a: &Answers, key: &str) -> Option<String> {
    day_fault(get(a, key)).map(|why| format!("`{key}` {why}"))
}

/// The first and last day of a row, or why a count cannot use it. `open` is the day a row
/// with no end day, or "present", runs to.
fn span<'a>(
    row: &'a Value,
    from: &str,
    to: &str,
    open: Option<&'a str>,
) -> Result<(&'a str, &'a str), String> {
    let day = |k: &str| match day_fault(row.get(k)) {
        Some(why) => Err(format!("`{k}` {why}")),
        None => Ok(sfield(row, k).unwrap_or_default()),
    };
    let first = day(from)?;
    if let Some(open) = open
        && (!truthy(row.get(to)) || sfield(row, to) == Some("present"))
    {
        return Ok((first, open));
    }
    let last = day(to)?;
    if last < first {
        return Err(format!("`{to}` is before `{from}`"));
    }
    Ok((first, last))
}

/// The rows of a list a count reads. A value that is no list is said.
fn count_rows<'a>(a: &'a Answers, k: &str, unusable: &mut Vec<String>) -> &'a [Value] {
    if get(a, k).is_some_and(|v| !v.is_array()) {
        unusable.push(format!("`{k}` is not a list"));
    }
    list(a, k)
}

/// The country of a row and its days, when both can be used. Each fault is added to
/// `unusable`: no row is left out without a word.
fn stay(
    row: &Value,
    at: &str,
    days: Result<(&str, &str), String>,
    unusable: &mut Vec<String>,
) -> Option<Stay> {
    let country = sfield(row, "country").unwrap_or("");
    if country.trim().is_empty() {
        unusable.push(format!("{at}: `country` is missing"));
    }
    let (from, to) = days
        .map_err(|why| unusable.push(format!("{at}: {why}")))
        .ok()?;
    (!country.trim().is_empty()).then(|| Stay {
        country: country.into(),
        from: from.into(),
        to: to.into(),
    })
}

/// What the police count finds.
#[derive(Debug, Clone)]
pub struct Police {
    /// Countries that need a certificate, each with the last day there.
    pub need: Vec<(String, String)>,
    /// Why there may be more. With this, an empty `need` is never "none needed".
    pub unknown: Option<String>,
}

/// Countries that need a police certificate: 183+ days in a row there in the 4 years before
/// signing, since age 18, before or after PR; not the country lived in right before PR.
pub fn police_countries(a: &Answers) -> Police {
    let mut why: Vec<String> = unusable_day(a, "sign_date").into_iter().collect();
    if get(a, "trips").is_none() {
        why.push("`trips` is missing".into());
    }
    if get(a, "addresses").is_none_or(|v| v.as_array().is_some_and(Vec::is_empty)) {
        why.push("`addresses` is missing".into());
    }
    let need = countries_before(a, sign_of(a), &mut why);
    why.extend(unread(a));
    // A home a file gave and nobody answered may be the one abroad.
    let homes = super::collect::row_fails(a).into_iter();
    why.extend(homes.filter(|f| f.0 == "addresses").map(|f| f.1));
    Police {
        need,
        unknown: (!why.is_empty()).then(|| {
            format!(
                "cannot tell if a police certificate is needed: {}",
                why.join("; ")
            )
        }),
    }
}

/// The travel rows a collect dropped. Each may be a trip or a stay abroad, so there is no
/// count and no police check until a `put` of the trips or a new collect answers them.
fn unread(a: &Answers) -> Option<String> {
    let notes = list(a, "_unread").iter().filter_map(|u| sfield(u, "note"));
    let notes: Vec<&str> = notes.collect();
    (!list(a, "_unread").is_empty()).then(|| format!("nomads rows not read: {}", notes.join("; ")))
}

/// The rows of the day count in Canada that cannot be used.
fn away_faults(a: &Answers) -> Vec<String> {
    let mut unusable = vec![];
    for k in ["trips", "temp_periods"] {
        count_rows(a, k, &mut unusable);
    }
    unusable.extend(store::row_faults(&count_state(a)));
    unusable
}

/// Says that the days in Canada cannot be counted, and which value is missing.
pub fn presence_unknown(a: &Answers) -> Option<String> {
    let mut why: Vec<String> = ["pr_date", "sign_date"]
        .iter()
        .filter_map(|k| unusable_day(a, k))
        .collect();
    if get(a, "trips").is_none() {
        why.push("`trips` is missing".into());
    }
    why.extend(away_faults(a));
    why.extend(unread(a));
    (!why.is_empty()).then(|| {
        format!(
            "cannot tell if you have enough days in Canada: {}",
            why.join("; ")
        )
    })
}

/// The checks of answered questions that start from the sign day, said when there is none
/// to start from. Each entry is a finding id and what to say.
pub fn window_unknown(a: &Answers) -> Vec<(&'static str, String)> {
    let Some(why) = unusable_day(a, "sign_date") else {
        return vec![];
    };
    [
        ("birth_date", "age", "cannot tell your age on the sign day"),
        (
            "addresses",
            "addresses",
            "cannot tell if addresses cover the 5 years",
        ),
        (
            "activities",
            "activities",
            "cannot tell if activities cover the 5 years",
        ),
        ("taxes", "taxes", "cannot tell which tax years are needed"),
        (
            "passports",
            "passports",
            "cannot tell if passports cover the 5 years",
        ),
    ]
    .into_iter()
    .filter(|(key, ..)| get(a, key).is_some())
    .map(|(_, id, text)| (id, format!("{text}: {why}")))
    .collect()
}

/// The count itself. It adds to `unusable` each row it could not use, with the reason.
fn countries_before(
    a: &Answers,
    sign: Option<&str>,
    unusable: &mut Vec<String>,
) -> Vec<(String, String)> {
    let open = sign.unwrap_or("present");
    let mut stays: Vec<Stay> = vec![];
    for (i, t) in count_rows(a, "trips", unusable).iter().enumerate() {
        let at = format!("`trips` row {}", i + 1);
        let whole = stay(t, &at, span(t, "left", "returned", None), unusable);
        let inner = match t.get("stays") {
            None | Some(Value::Null) => &[][..],
            Some(Value::Array(s)) => s,
            Some(_) => {
                unusable.push(format!("{at}: `stays` is not a list"));
                &[]
            }
        };
        // The day you leave and the day you come back count too: a missing certificate
        // costs more than an extra one.
        if inner.is_empty() {
            stays.extend(whole);
            continue;
        }
        let mut own: Vec<Stay> = inner
            .iter()
            .enumerate()
            .filter_map(|(j, s)| {
                let at = format!("{at} stay {}", j + 1);
                stay(s, &at, span(s, "from", "to", None), unusable)
            })
            .collect();
        // Inside one trip a short gap is travel, as when the trip was made: it does not
        // end a stay in a country.
        own.sort_by_key(|s| (s.country.to_lowercase(), s.from.clone()));
        own.dedup_by(|s, last| {
            let same =
                last.country.eq_ignore_ascii_case(&s.country) && s.from <= plus_days(&last.to, 2);
            if same && s.to > last.to {
                last.to = s.to.clone();
            }
            same
        });
        stays.extend(own);
    }
    let mut homes: Vec<Stay> = vec![];
    for (i, x) in count_rows(a, "addresses", unusable).iter().enumerate() {
        if !c::canada(sfield(x, "country")) {
            let at = format!("`addresses` row {}", i + 1);
            homes.extend(stay(x, &at, span(x, "from", "to", Some(open)), unusable));
        }
    }
    stays.extend(homes.iter().cloned());
    let Some(sign) = sign else {
        return vec![];
    };
    let back = minus_months(sign, 12 * POLICE_YEARS as u32);
    // A birth day that cannot be used cuts nothing off.
    let adult = get(a, "birth_date")
        .filter(|b| day_fault(Some(b)).is_none())
        .and_then(Value::as_str)
        .map(|b| {
            iso(d(b)
                .checked_add_months(Months::new(12 * AGE_MIN as u32))
                .unwrap_or_default())
        })
        .unwrap_or_else(|| back.clone());
    let from = if adult > back { adult } else { back };
    // Join back-to-back stays in one country.
    stays.sort_by(|p, q| p.from.cmp(&q.from));
    let mut merged: Vec<Stay> = vec![];
    for s in stays {
        // The latest stay in the same country: a stay elsewhere may sort between the two.
        if let Some(last) = merged
            .iter_mut()
            .rev()
            .find(|m| m.country.eq_ignore_ascii_case(&s.country))
            && s.from <= plus_days(&last.to, 1)
        {
            if s.to > last.to {
                last.to = s.to;
            }
            continue;
        }
        merged.push(s);
    }
    // The country of origin: where you lived (an address, never a trip) right before PR,
    // when that home ends within a month of it.
    let pr = vday(get(a, "pr_date"));
    let origin = pr.and_then(|pr| {
        let mut before: Vec<&Stay> = homes.iter().filter(|s| s.from.as_str() < pr).collect();
        before.sort_by(|p, q| p.to.cmp(&q.to));
        before
            .last()
            .filter(|b| b.to >= plus_days(pr, -31))
            .map(|b| b.country.to_lowercase())
    });
    let mut need: Vec<(String, String)> = vec![];
    for s in &merged {
        let lo = if s.from > from {
            s.from.clone()
        } else {
            from.clone()
        };
        let hi = if s.to.as_str() < sign {
            s.to.clone()
        } else {
            sign.to_string()
        };
        if hi < lo || days(&lo, &hi) < POLICE_DAYS {
            continue;
        }
        // Origin is left out only for the time before PR.
        if origin.as_deref() == Some(&s.country.to_lowercase()) {
            let after = match pr {
                Some(p) if p > lo.as_str() => p.to_string(),
                _ => lo.clone(),
            };
            if hi < after || days(&after, &hi) < POLICE_DAYS {
                continue;
            }
        }
        let k = s.country.to_lowercase();
        match need.iter_mut().find(|(c, _)| c.to_lowercase() == k) {
            Some(n) => {
                if n.1 < s.to {
                    n.1 = s.to.clone();
                }
            }
            None => {
                let name = merged
                    .iter()
                    .find(|m| m.country.to_lowercase() == k)
                    .unwrap();
                need.push((name.country.clone(), s.to.clone()));
            }
        }
    }
    need
}

pub(crate) fn as_bool(v: &Value) -> Value {
    if let Value::String(s) = v {
        let t = s.trim().to_lowercase();
        if ["yes", "y", "true", "oui"].contains(&t.as_str()) {
            return Value::Bool(true);
        }
        if ["no", "n", "false", "non"].contains(&t.as_str()) {
            return Value::Bool(false);
        }
    }
    v.clone()
}

/// A yes or no written as text counts as the answer.
pub fn normalize(a: &Answers) -> Answers {
    let mut out = a.clone();
    for k in BOOL_KEYS {
        if let Some(v) = out.get_mut(*k) {
            *v = as_bool(v);
        }
    }
    if let Some(Value::Object(t)) = out.get_mut("taxes") {
        if let Some(v) = t.get_mut("cra_consent") {
            *v = as_bool(v);
        }
        if let Some(Value::Array(ys)) = t.get_mut("years") {
            for y in ys.iter_mut().filter_map(Value::as_object_mut) {
                for k in ["required", "filed"] {
                    if let Some(v) = y.get_mut(k) {
                        *v = as_bool(v);
                    }
                }
            }
        }
    }
    out
}

struct F(Vec<Finding>);
impl F {
    fn push(&mut self, id: &str, level: &'static str, msg: impl Into<String>) {
        self.0.push(Finding {
            id: id.into(),
            level,
            msg: msg.into(),
        });
    }
    fn ok(&mut self, id: &str, m: impl Into<String>) {
        self.push(id, "OK", m)
    }
    fn warn(&mut self, id: &str, m: impl Into<String>) {
        self.push(id, "WARN", m)
    }
    fn fail(&mut self, id: &str, m: impl Into<String>) {
        self.push(id, "FAIL", m)
    }
}

fn spans_of(v: &[Value], from: &str, to: &str) -> Vec<(String, String)> {
    v.iter().map(|x| (js(x.get(from)), js(x.get(to)))).collect()
}

/// The one compare: stays the nomads files showed since the last `put` of trips that no
/// saved trip covers, joined into trips for the message.
pub fn uncovered_text(a: &Answers) -> Option<String> {
    let trips = list(a, "trips");
    let covered = |from: &str, to: &str| {
        trips.iter().any(|t| {
            sfield(t, "left").is_some_and(|d| d <= from)
                && sfield(t, "returned").is_some_and(|d| d >= to)
        })
    };
    let gone: Vec<c::Stay> = list(a, "_shown")
        .iter()
        .filter_map(|s| {
            let (from, to) = (sfield(s, "from")?, sfield(s, "to")?);
            (!covered(from, to)).then(|| c::Stay {
                from: from.into(),
                to: to.into(),
                city: None,
                country: sfield(s, "country").unwrap_or("").into(),
            })
        })
        .collect();
    (!gone.is_empty()).then(|| stays_text(&gone))
}

/// Bump when an older draft's trips can no longer be trusted as read in full.
pub const READER: u64 = 1;

/// What stands for a row whose older version kept only its id.
pub const OLDER_ROW: &str = "a row an older version's `put` answered: its days were not kept, so check your trips against the whole file";

/// The days of a stay a `put` answered that no saved trip covers, as the trips that would
/// cover them. The day at each end is a border day, so it may differ. A stay with no full
/// day inside loses none, but some trip must still touch it.
fn left_out(from: &str, to: &str, trips: &[Value]) -> Vec<(String, String)> {
    let spans: Vec<(&str, &str)> = trips
        .iter()
        .filter_map(|t| Some((sfield(t, "left")?, sfield(t, "returned")?)))
        .collect();
    let touched = spans.iter().any(|(l, r)| *l <= to && *r >= from);
    let whole = || vec![(from.to_string(), to.to_string())];
    let day = |d: &str| chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").ok();
    let (Some(first), Some(last)) = (day(from), day(to)) else {
        return if touched { vec![] } else { whole() };
    };
    let text = |d: chrono::NaiveDate| d.format("%Y-%m-%d").to_string();
    let mut out: Vec<(String, String)> = vec![];
    let mut open: Option<String> = None;
    let mut before = first;
    for d in first.iter_days().skip(1).take_while(|d| *d < last) {
        let at = text(d);
        if spans
            .iter()
            .any(|(l, r)| *l <= at.as_str() && at.as_str() <= *r)
        {
            if let Some(start) = open.take() {
                out.push((start, at));
            }
        } else if open.is_none() {
            open = Some(text(before));
        }
        before = d;
    }
    if let Some(start) = open {
        out.push((start, to.to_string()));
    }
    if out.is_empty() && !touched {
        return whole();
    }
    out
}

/// One name for a country, so that "USA" and "United States" agree.
pub(crate) fn country_name(name: &str) -> String {
    let name = name.trim();
    if c::canada(Some(name)) {
        return "canada".into();
    }
    c::ICAO
        .iter()
        .find(|(code, _)| code.eq_ignore_ascii_case(name))
        .map_or(name, |(_, full)| full)
        .to_lowercase()
}

/// A trip's country may name one country or several ("France, Peru").
fn names_country(trip: &str, country: &str) -> bool {
    let want = country_name(country);
    country_name(trip) == want || trip.split(',').any(|part| country_name(part) == want)
}

/// A saved trip answers a row not read when it covers the days the row gave, in the country
/// it gave. A row that gave no day cannot be answered.
fn row_answered(row: &Value, trips: &[Value]) -> bool {
    let (from, to) = (sfield(row, "from"), sfield(row, "to"));
    let country = sfield(row, "country").unwrap_or("");
    trips.iter().any(|t| {
        let (Some(left), Some(back)) = (sfield(t, "left"), sfield(t, "returned")) else {
            return false;
        };
        let days = match (from, to) {
            (Some(a), Some(b)) => left <= a.min(b) && back >= a.max(b),
            (Some(a), None) => left <= a && back > a,
            (None, Some(b)) => left < b && back >= b,
            (None, None) => false,
        };
        let there = sfield(t, "country").unwrap_or("");
        days && (country.is_empty() || names_country(there, country))
    })
}

/// The days of the stays a `put` answered that have passed by `today`; none of a stay that
/// ended before the 5-year window of the sign day. Why a day is not in the trips is not
/// guessed.
fn answered_stays(a: &Answers, today: &str) -> Vec<c::Stay> {
    past_stays(a, "_settled", today)
}

/// The stays of one record, cut the way `answered_stays` says.
fn past_stays(a: &Answers, record: &str, today: &str) -> Vec<c::Stay> {
    let start = sign_of(a).map(|s| minus_months(s, 12 * WINDOW_YEARS as u32));
    let mut stays: Vec<c::Stay> = list(a, record)
        .iter()
        .filter_map(|s| {
            let (from, to) = (sfield(s, "from")?, sfield(s, "to")?);
            let end = to.min(today);
            if end < from || start.as_deref().is_some_and(|start| end < start) {
                return None;
            }
            Some(c::Stay {
                from: from.into(),
                to: end.into(),
                city: None,
                country: sfield(s, "country").unwrap_or("").into(),
            })
        })
        .collect();
    stays.sort_by(|a, b| (&a.from, &a.to).cmp(&(&b.from, &b.to)));
    stays
}

/// The parts of the answered stays that no saved trip covers. Stays that share a border
/// day are one absence, so that day is checked too.
fn not_covered(stays: &[c::Stay], trips: &[Value]) -> Vec<c::Stay> {
    let mut joined: Vec<(&str, &str, Vec<&c::Stay>)> = vec![];
    for s in stays {
        match joined.last_mut() {
            Some((_, to, parts)) if s.from.as_str() <= *to => {
                *to = (*to).max(&s.to);
                parts.push(s);
            }
            _ => joined.push((&s.from, &s.to, vec![s])),
        }
    }
    let mut out = vec![];
    for (from, to, parts) in joined {
        for (first, last) in left_out(from, to, trips) {
            let piece = |s: &c::Stay| c::Stay {
                from: s.from.clone().max(first.clone()),
                to: s.to.clone().min(last.clone()),
                city: None,
                country: s.country.clone(),
            };
            let inside = parts.iter().filter(|s| s.from < last && s.to > first);
            let before = out.len();
            out.extend(inside.map(|s| piece(s)));
            if out.len() == before {
                out.extend(
                    parts
                        .iter()
                        .filter(|s| s.from <= last && s.to >= first)
                        .map(|s| piece(s)),
                );
            }
        }
    }
    out
}

/// Stays whose days a saved trip covers, but under another country.
fn other_country(stays: &[c::Stay], trips: &[Value]) -> Vec<c::Stay> {
    stays
        .iter()
        .filter(|s| !s.country.is_empty())
        .filter(|s| {
            let mut over = trips
                .iter()
                .filter(|t| {
                    let (Some(left), Some(back)) = (sfield(t, "left"), sfield(t, "returned"))
                    else {
                        return false;
                    };
                    left < s.to.as_str() && back > s.from.as_str()
                })
                .peekable();
            over.peek().is_some()
                && !over.any(|t| {
                    let there = sfield(t, "country").unwrap_or("");
                    there.is_empty() || names_country(there, &s.country)
                })
        })
        .cloned()
        .collect()
}

/// Stays the files showed in another country than the trips you `put`: the answered ones,
/// and those read since. A file that names a new country for a stay wins over its old one.
pub fn country_warning(a: &Answers, today: &str) -> Option<String> {
    let trips = list(a, "trips");
    let mut stays = answered_stays(a, today);
    stays.extend(past_stays(a, "_shown", today));
    let elsewhere = other_country(&stays, trips);
    let who = if a.contains_key("_settled") {
        "your `put` names"
    } else {
        "the saved trips name"
    };
    (!elsewhere.is_empty()).then(|| {
        format!(
            "{who} another country than the nomads files showed for: {}; police certificates follow your trips, so check the country",
            stays_text(&elsewhere)
        )
    })
}

/// What a `put` answered that the saved trips do not cover, and the rows it answered unread
/// that they do not. A `put` stays the answer, so these warn: a `put` of part of the list
/// is never silent.
pub fn answered_warnings(a: &Answers, today: &str) -> Vec<String> {
    let trips = list(a, "trips");
    let stays = answered_stays(a, today);
    let gone = not_covered(&stays, trips);
    let mut rows: Vec<String> = vec![];
    for r in list(a, "_settled_rows") {
        let line = match sfield(r, "note") {
            // Its days were not kept, whatever it gave.
            None | Some(OLDER_ROW) => OLDER_ROW.to_string(),
            Some(_) if row_answered(r, trips) => continue,
            Some(note) => {
                let days: Vec<&str> = ["from", "to"].iter().filter_map(|k| sfield(r, k)).collect();
                if days.is_empty() {
                    format!("{note} (it gave no day, so this warning stays)")
                } else {
                    format!("{note} [{}]", days.join(" to "))
                }
            }
        };
        if !rows.contains(&line) {
            rows.push(line);
        }
    }
    let mut out = vec![];
    if !gone.is_empty() {
        out.push(format!(
            "no trip of your `put` covers these days the nomads files showed: {}; if they are real, `put` the whole list with them; if they are not real, this warning can stay and is safe",
            stays_text(&gone)
        ));
    }
    out.extend(country_warning(a, today));
    if !rows.is_empty() {
        out.push(format!(
            "nomads rows not read that your `put` answered: {}; check that your trips cover them",
            rows.join("; ")
        ));
    }
    out
}

/// Stays in date order, joined into trips for a message.
fn stays_text(stays: &[c::Stay]) -> String {
    let mut stays = stays.to_vec();
    stays.sort_by(|a, b| (&a.from, &a.to).cmp(&(&b.from, &b.to)));
    let named: Vec<String> = trips_from_stays(&stays)
        .iter()
        .map(|t| {
            let part = |k: &str| sfield(t, k).unwrap_or("");
            let days = format!("{} to {}", part("left"), part("returned"));
            match part("country") {
                "" => days,
                country => format!("{days} ({country})"),
            }
        })
        .collect();
    named.join("; ")
}

/// Says which days two saved trips share, and what they do to the count and the sign day.
/// It looks only at the saved trips, so it shows with or without any file.
pub fn shared_day_warning(a: &Answers, today: &str) -> Option<String> {
    let trips = good_trips(a);
    let days: Vec<String> = store::shared_days(&trips).into_iter().map(iso).collect();
    if days.is_empty() {
        return None;
    }
    let mut msg = format!(
        "two saved trips share these days: {}; each counts as a day in Canada only if you came home that day and left again; if not, `put` one trip for the whole absence",
        days.join(", ")
    );
    if let Some(sign) = sign_of(a)
        && let Some(p) = count(a, sign, today)
    {
        let derived = a.get("_sources").and_then(|s| sfield(s, "sign_date")) == Some("derived");
        let needs_shared = p.shared_counted > 0 && p.total - p.shared_counted < p.needed;
        let short = p.total < p.needed;
        if !derived {
            write!(
                msg,
                "; {}",
                store::counted_shared(p.shared_counted, " for your sign day")
            )
            .ok();
            // The owner's day stays. `earliest` is counted without the shared days.
            if needs_shared {
                // Searched from the typed day, or from today when it has passed: never a
                // day before it, and never one the tool would refuse.
                let from = sign.max(today);
                let from_sign = count(a, sign, from);
                let when = if sign < today { "from today, " } else { "" };
                let safe = match from_sign.and_then(|p| p.earliest).as_deref() {
                    Some(day) => format!(": {when}the first day with enough days is {day}"),
                    None => String::new(),
                };
                let even = if short {
                    "even with the shared days"
                } else {
                    "without them"
                };
                write!(msg, "; {even}, your sign day {sign} is too early{safe}").ok();
            }
        } else if needs_shared {
            let needs = if short {
                "is too early, even with the shared days"
            } else {
                "needs shared days"
            };
            write!(
                msg,
                "; the saved sign day {sign} {needs}: `collect` again, or `put` your own sign_date"
            )
            .ok();
        } else if p.earliest != p.earliest_with_shared {
            write!(
                msg,
                "; the tool worked out the sign day without them (with them the first day would be {})",
                p.earliest_with_shared.as_deref().unwrap_or("?")
            )
            .ok();
        }
    }
    Some(msg)
}

/// What the nomads files showed that the saved trips do not answer (blocks), and days from
/// that list or a plan that can be off.
fn unchecked_border_days(a: &Answers, today: &str, f: &mut F) {
    let notes = |k: &str| {
        let v: Vec<&str> = list(a, k).iter().filter_map(Value::as_str).collect();
        v.join("; ")
    };
    let source = a.get("_sources").and_then(|s| sfield(s, "trips"));
    let owned = source.is_some_and(|s| s != "nomads");
    let unread: Vec<&str> = list(a, "_unread")
        .iter()
        .filter_map(|u| sfield(u, "note"))
        .collect();
    if !unread.is_empty() {
        f.fail(
            "trips",
            format!(
                "nomads rows not read, so an absence may be missing: {}; fix them in the whole file and `collect nomads` again (a row clears once a stay not read before, with every day, country and city the row gave, is read; else only with `put`), or check every trip and `put` the trips. For a trip still going on, write your sign day as its end day, and correct it once you are back",
                unread.join("; ")
            ),
        );
    }
    if let Some(gone) = uncovered_text(a) {
        f.fail(
            "trips",
            if owned {
                format!("the nomads files show days abroad that your trips do not cover: {gone}; check every trip and `put` the trips (a collect never changes trips you put)")
            } else {
                format!("a nomads collect dropped or shortened saved trips: {gone}; `collect nomads` with the whole file, or if the file is right, check every trip and `put` the trips")
            },
        );
    }
    for w in answered_warnings(a, today) {
        f.warn("trips", w);
    }
    // An older reader skipped rows without a word, and kept no record of them.
    if source == Some("nomads")
        && a.get("_reader")
            .and_then(Value::as_u64)
            .is_none_or(|v| v < READER)
    {
        f.fail(
            "trips",
            "an older version read these trips and could skip rows: `collect nomads` with the whole file again, or check every trip and `put` the trips",
        );
    }
    // A plan whose day passed with no newer file: the owner may still be away.
    let past: Vec<String> = list(a, "_shown")
        .iter()
        .filter_map(|s| {
            let (from, to, seen) = (sfield(s, "from")?, sfield(s, "to")?, sfield(s, "seen")?);
            (to > seen && to <= today).then(|| format!("{from} to {to}"))
        })
        .collect();
    if !past.is_empty() {
        f.warn(
            "trips",
            format!(
                "a planned end day has passed: {}; `collect nomads` again, or correct the end day",
                past.join("; ")
            ),
        );
    }
    // The owner's `put` before a return day was a plan too, until a later `put`.
    let put_day = a.get("_put_day").and_then(Value::as_str);
    let unconfirmed: Vec<String> = list(a, "trips")
        .iter()
        .filter_map(|t| {
            let (left, back) = (sfield(t, "left")?, sfield(t, "returned")?);
            let ahead = put_day.is_some_and(|p| back > p) && source != Some("nomads");
            (ahead && back <= today).then(|| format!("{left} to {back}"))
        })
        .collect();
    if !unconfirmed.is_empty() {
        f.warn(
            "trips",
            format!(
                "you saved a trip with `put` before its return day, and that day has passed: {}; `put` the trips again with the day you got back",
                unconfirmed.join("; ")
            ),
        );
    }
    let planned: Vec<String> = list(a, "trips")
        .iter()
        .filter_map(|t| {
            let (left, back) = (sfield(t, "left")?, sfield(t, "returned")?);
            (source.is_some() && back > today).then(|| format!("{left} to {back}"))
        })
        .collect();
    if !planned.is_empty() {
        f.warn(
            "trips",
            format!(
                "a trip that ends after today is a plan: {}; correct its end day once you are back",
                planned.join("; ")
            ),
        );
    }
    let noted = notes("_noted");
    if !noted.is_empty() {
        f.warn(
            "trips",
            format!(
                "nomads rows not read in full: {noted}; check that your trips and days in Canada cover them"
            ),
        );
    }
    let from_nomads = |k: &str| a.get("_sources").and_then(|s| sfield(s, k)) == Some("nomads");
    let temps = list(a, "temp_periods").len();
    if from_nomads("temp_periods") && temps > 0 {
        f.warn(
            "temp_periods",
            format!(
                "{temps} stay(s) in Canada before PR come from the nomads list only, which holds arrival days: check each day and status, then `put` temp_periods"
            ),
        );
    }
    let trips = list(a, "trips");
    if !from_nomads("trips") || trips.is_empty() {
        return;
    }
    // The collector marks each trip where it read a 2-day gap as travel.
    let joined: Vec<&str> = trips
        .iter()
        .filter(|t| t.get("gap_joined") == Some(&Value::Bool(true)))
        .filter_map(|t| vday(t.get("left")))
        .collect();
    let gap = if joined.is_empty() {
        String::new()
    } else {
        format!(
            ". Joined across a 2-day gap: the trip(s) that left {} (if you came back to Canada then, split it)",
            joined.join(", ")
        )
    };
    let n = trips.len();
    let noun = if n == 1 { "trip has" } else { "trips have" };
    f.warn(
        "trips",
        format!(
            "{n} {noun} border days from the nomads list only, which holds arrival days: check each leave and return day against your tickets and CBSA travel history, then `put` the trips{gap}"
        ),
    );
}

pub fn judge_answers(raw: &Answers, today: &str) -> Vec<Finding> {
    let a = normalize(raw);
    let mut f = F(vec![]);
    let has = |k: &str| get(&a, k).is_some();
    for (k, q) in questions() {
        if !has(k) {
            f.push(k, "ASK", q);
        }
    }
    for k in BOOL_KEYS {
        if has(k) && !a[*k].is_boolean() {
            f.fail(k, format!("{k}: answer yes or no"));
        }
    }

    // Simple answers.
    let s = |k: &str| get(&a, k).and_then(Value::as_str);
    if has("method") && !matches!(s("method"), Some("online" | "paper")) {
        f.fail("method", "method is online or paper");
    }
    if has("service_language") && !matches!(s("service_language"), Some("English" | "French")) {
        f.fail("service_language", "service language is English or French");
    }
    // An unquoted number drops its leading zeros.
    if get(&a, "uci").is_some_and(Value::is_number) {
        f.fail(
            "uci",
            "write uci in quotes (\"...\") so its leading zeros stay",
        );
    }
    let taxes = get(&a, "taxes")
        .cloned()
        .unwrap_or(Value::Object(Map::new()));
    if taxes.get("sin").is_some_and(Value::is_number) {
        f.fail(
            "taxes",
            "taxes: write the SIN in quotes (\"...\") so its leading zeros stay",
        );
    }
    if let Some(u) = get(&a, "uci")
        && !u.is_number()
        && !all_digits(&strip(&js(Some(u))), &[8, 10])
    {
        f.fail(
            "uci",
            "the UCI is 8 or 10 digits (PR card: next to the photo)",
        );
    }
    if let Some(n) = get(&a, "name")
        && !(truthy(n.get("family")) || truthy(n.get("given")))
    {
        f.fail("name", "the name is empty");
    }
    if has("marital_status") && !MARITAL.contains(&js(get(&a, "marital_status")).as_str()) {
        f.fail(
            "marital_status",
            format!("marital status is one of: {}", MARITAL.join(", ")),
        );
    }
    for k in ["birth_date", "pr_date", "sign_date"] {
        match vday(get(&a, k)) {
            None if has(k) => f.fail(k, format!("{k} must be a date YYYY-MM-DD")),
            Some(day) if !parse_day(day).is_some_and(real_year) => {
                f.fail(k, format!("{k} must be a year from 1900 to 2100"));
            }
            _ => {}
        }
    }
    if let Some(c) = get(&a, "contact") {
        for k in ["address", "postal_code", "phone"] {
            if !truthy(c.get(k)) {
                f.fail("contact", format!("contact.{k} is missing"));
            }
        }
        let postal = Regex::new(r"^[A-Za-z]\d[A-Za-z] ?\d[A-Za-z]\d$").unwrap();
        if let Some(p) = sfield(c, "postal_code").filter(|p| !p.is_empty())
            && !postal.is_match(p)
        {
            f.fail(
                "contact",
                "contact.postal_code is not a Canadian postal code (A1A 1A1)",
            );
        }
        let email = Regex::new(r"^\S+@\S+\.\S+$").unwrap();
        if (s("certificate") == Some("electronic") || s("method") == Some("online"))
            && !email.is_match(sfield(c, "email").unwrap_or(""))
        {
            f.fail(
                "contact",
                "an email is needed (online applications and e-certificates use it)",
            );
        }
    }
    if has("ids") {
        let kinds = id_kinds();
        let ids: Vec<String> = list(&a, "ids").iter().map(|x| js(Some(x))).collect();
        let bad: Vec<&str> = ids
            .iter()
            .map(String::as_str)
            .filter(|x| !kinds.contains(x))
            .collect();
        if ids.len() != 2 {
            f.fail("ids", "copy exactly two IDs");
        } else if !bad.is_empty() {
            f.fail(
                "ids",
                format!("unknown ID kind; kinds: {}", kinds.join(", ")),
            );
        } else if ids.iter().any(|x| x == "pr-card")
            && !ids.iter().any(|x| CANADIAN_GOV_IDS.contains(&x.as_str()))
        {
            f.fail(
                "ids",
                "with a PR card, the other ID must be issued by a Canadian federal, provincial or territorial government",
            );
        } else {
            f.ok("ids", "two IDs fit the rule");
        }
    }
    let b = |k: &str| get(&a, k).and_then(Value::as_bool);
    if b("prohibitions_none") == Some(false) {
        f.fail(
            "prohibitions_none",
            "a prohibition may apply: talk to a lawyer before you apply",
        );
    }
    if b("representative") == Some(true) {
        f.warn(
            "representative",
            "send the Use of a Representative form (IMM 5476); to have them submit for you, apply on paper",
        );
    }
    if b("name_changed_since_pr") == Some(true) {
        f.warn("name_changed_since_pr", "add the name change documents");
    }
    if let Some(acc) = s("accommodation")
        && !acc.is_empty()
        && !acc.eq_ignore_ascii_case("none")
    {
        f.warn(
            "accommodation",
            "pick the accommodation in the form; IRCC may contact you about it",
        );
    }

    unchecked_border_days(&a, today, &mut f);
    for (id, msg) in super::collect::row_fails(&a) {
        f.fail(id, msg);
    }
    if today > CHECKLIST_REVIEW_BY {
        f.warn(
            "checklist",
            format!(
                "the document checklist (CIT 0007, version {CHECKLIST_VERSION}) was last checked on {CHECKLIST_AS_OF}: compare your documents with {CHECKLIST_PAGE} before you upload"
            ),
        );
    }

    let broken = bad_rows(&a);
    for (id, msg) in &broken {
        f.fail(id, msg.clone());
    }
    if let Some(w) = presence_unknown(&a) {
        f.warn("presence", w);
    }
    let police = police_countries(&a);
    if let Some(w) = &police.unknown {
        f.warn("police", w.clone());
    }
    // Said once: by the presence check when that fails, else on its own.
    let mut shared = shared_day_warning(&a, today);
    let Some(sign) = sign_of(&a).map(str::to_string) else {
        for (id, w) in window_unknown(&a) {
            f.warn(id, w);
        }
        if let Some(w) = shared {
            f.warn("trips", w);
        }
        return f.0;
    };
    let sign = sign.as_str();
    let win_from = minus_months(sign, 12 * WINDOW_YEARS as u32);
    let win_to = plus_days(sign, -1);
    if sign < today {
        f.fail(
            "sign_date",
            "the sign day is in the past: pick a new one and recount",
        );
    }

    // Age, language and test.
    if let Some(birth) = vday(get(&a, "birth_date")) {
        let age = age_on(birth, sign);
        if age < AGE_MIN {
            f.fail(
                "birth_date",
                "under 18 on the sign day: this is the adult process",
            );
        }
        let needs_lang = (AGE_MIN..=AGE_MAX).contains(&age);
        if needs_lang && has("language_proof") {
            let lp = js(get(&a, "language_proof"));
            if !LANGUAGE_PROOF.contains(&lp.as_str()) {
                f.fail(
                    "language_proof",
                    format!("language proof is one of: {}", LANGUAGE_PROOF.join(", ")),
                );
            } else if lp == "none" {
                f.fail(
                    "language_proof",
                    format!(
                        "you are {age} on the sign day: ages 18 to 54 must send proof of English or French (CLB/NCLC 4)"
                    ),
                );
            } else {
                f.ok("language_proof", "language proof chosen");
            }
        }
        if age >= AGE_MIN {
            f.ok(
                "age",
                if needs_lang {
                    "18 to 54 on the sign day: language proof and the test apply"
                } else {
                    "55 or older on the sign day: no language proof and no test"
                },
            );
        }
    }

    // Trips: in order, not overlapping.
    let mut st = good_trips(&a);
    st.sort_by(|p, q| p.left.cmp(&q.left));
    for w in st.windows(2) {
        if w[1].left < w[0].returned {
            f.fail(
                "trips",
                format!("trips overlap: {} and {}", w[0].left, w[1].left),
            );
        }
    }

    // Physical presence.
    if has("trips")
        && let Some(p) = count(&a, sign, today)
    {
        if !p.met
            && p.shared_counted > 0
            && let Some(w) = shared.take()
        {
            f.fail(
                "presence",
                format!(
                    "{} days in Canada in the 5 years before {sign}, {} needed: {w}",
                    p.total, p.needed
                ),
            );
        } else if !p.met {
            let e = p
                .earliest
                .as_ref()
                .map(|e| format!("; earliest sign day {e}"))
                .unwrap_or_default();
            f.fail(
                "presence",
                format!(
                    "{} days in Canada in the 5 years before {sign}: {} short of {}{e}",
                    p.total, p.short_by, p.needed
                ),
            );
        } else if p.total - p.needed < 30 {
            f.warn(
                "presence",
                format!(
                    "{} days, only {} over {}: IRCC suggests applying with more; a later sign day adds days",
                    p.total,
                    p.total - p.needed,
                    p.needed
                ),
            );
        } else {
            f.ok(
                "presence",
                format!("{} days in Canada ({} needed)", p.total, p.needed),
            );
        }
    }

    // Address and activity history: the whole 5 years, no gaps.
    for k in ["addresses", "activities"] {
        if !has(k) {
            continue;
        }
        let rows = list(&a, k);
        // With a row that cannot be used, a gap would be a second thing to fix for one fault.
        if rows
            .iter()
            .any(|x| row_fault(x, "from", "to", open_end(x), &[]).is_some())
            || !a[k].is_array()
        {
            continue;
        }
        for x in rows {
            let (fr, to) = (js(x.get("from")), js(x.get("to")));
            if up_to(&to, sign) < fr.as_str() {
                f.fail(
                    k,
                    format!("{k}: the row from {fr} starts after the sign day"),
                );
            }
        }
        let g = gaps(&spans_of(rows, "from", "to"), &win_from, sign, sign);
        if g.is_empty() {
            f.ok(k, format!("{k} cover {win_from} to {sign}"));
        } else {
            let list: Vec<String> = g.iter().map(|(x, y)| format!("{x} to {y}")).collect();
            f.fail(
                k,
                format!(
                    "{k} leave gaps in {win_from} to {sign}: {} (a gap sends the application back)",
                    list.join(", ")
                ),
            );
        }
    }

    // Taxes: each of the 5 tax years; filed at least 3 of the years you had to.
    if has("taxes") {
        let years: &[Value] = taxes
            .get("years")
            .and_then(Value::as_array)
            .map_or(&[], |v| v);
        let sy = d(sign).year();
        let want: Vec<i64> = (0..WINDOW_YEARS)
            .map(|i| i64::from(sy - WINDOW_YEARS + i))
            .collect();
        let year_of = |x: &Value| x.get("year").and_then(Value::as_i64);
        let miss: Vec<String> = want
            .iter()
            .filter(|y| !years.iter().any(|x| year_of(x) == Some(**y)))
            .map(i64::to_string)
            .collect();
        if !miss.is_empty() {
            f.fail(
                "taxes",
                format!(
                    "taxes: add the years {} (had to file? filed?)",
                    miss.join(", ")
                ),
            );
        }
        // Only the years in the window count.
        let required: Vec<&Value> = years
            .iter()
            .filter(|x| truthy(x.get("required")) && year_of(x).is_some_and(|y| want.contains(&y)))
            .collect();
        let sin = strip(&taxes.get("sin").map(|v| js(Some(v))).unwrap_or_default());
        if !required.is_empty() && !all_digits(&sin, &[9]) {
            f.fail("taxes", "taxes: the SIN is 9 digits");
        }
        let filed = required.iter().filter(|x| truthy(x.get("filed"))).count();
        let short = required.len() >= 3 && filed < 3;
        if short {
            f.fail(
                "taxes",
                format!("taxes: filed {filed} of the years you had to; you need at least 3 in the 5 years"),
            );
        }
        for x in required.iter().filter(|x| !truthy(x.get("filed"))) {
            f.warn(
                "taxes",
                format!(
                    "taxes: {} had to be filed but was not; file it before you apply",
                    js(x.get("year"))
                ),
            );
        }
        if !taxes.get("cra_consent").is_some_and(Value::is_boolean) {
            f.fail(
                "taxes",
                "taxes: answer yes or no to sharing tax details (cra_consent)",
            );
        }
        if miss.is_empty() && !short {
            f.ok("taxes", "taxes answered for each year");
        }
    }

    // Passports: every one held in the window, with dates that cover it.
    if has("passports") {
        let ps = list(&a, "passports");
        for x in ps {
            if !truthy(x.get("number"))
                || !truthy(x.get("country"))
                || vday(x.get("issued")).is_none()
                || vday(x.get("expires")).is_none()
            {
                f.fail(
                    "passports",
                    "passports: each needs number, country, issued and expires dates",
                );
            }
        }
        let spans: Vec<(String, String)> = ps
            .iter()
            .filter_map(|x| {
                Some((
                    vday(x.get("issued"))?.to_string(),
                    vday(x.get("expires"))?.to_string(),
                ))
            })
            .collect();
        let g = gaps(&spans, &win_from, &win_to, sign);
        if g.is_empty() {
            f.ok("passports", "passports cover the 5 years");
        } else {
            let list: Vec<String> = g.iter().map(|(x, y)| format!("{x} to {y}")).collect();
            f.warn(
                "passports",
                format!(
                    "no passport listed for {}: list every passport you held in the 5 years",
                    list.join(", ")
                ),
            );
        }
    }

    if let Some(w) = shared {
        f.warn("trips", w);
    }

    // Police certificates: each country with 183+ days in a row in the last 4 years.
    // Missing addresses can only add countries, so what the trips show is said without them.
    {
        let have = list(&a, "police_certificates");
        let six = minus_months(sign, 6);
        for (country, last) in &police.need {
            let c = have
                .iter()
                .find(|x| sfield(x, "country").is_some_and(|c| c.eq_ignore_ascii_case(country)));
            match c.map(|c| vday(c.get("issued"))) {
                None => f.fail(
                    "police",
                    format!(
                        "police certificate needed from {country} (183+ days in a row in the last 4 years); ask early, it can take months"
                    ),
                ),
                Some(issued) if issued.is_none_or(|i| i < last.as_str() && i < six.as_str()) => f.fail(
                    "police",
                    format!(
                        "the {country} certificate must be issued after your last stay there ({last}) or within 6 months of signing"
                    ),
                ),
                Some(_) => f.ok("police", format!("police certificate from {country} is in time")),
            }
        }
        if police.need.is_empty() && police.unknown.is_none() {
            f.ok("police", "no police certificate needed from the answers");
        }
    }
    f.0
}

// ---- The screen judge ----

#[derive(Debug, Clone, Serialize)]
pub struct ScreenFinding {
    pub label: String,
    pub level: &'static str, // MATCH, MISMATCH, EMPTY, UNKNOWN
    pub msg: String,
}

#[derive(Clone, Copy, Debug)]
enum Kind {
    Text,
    Digits,
    Phone,
    Code,
    Day,
    Bool,
}
impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Text => "text",
            Kind::Digits => "digits",
            Kind::Phone => "phone",
            Kind::Code => "code",
            Kind::Day => "day",
            Kind::Bool => "bool",
        }
    }
}

fn path<'a>(a: &'a Answers, p: &[&str]) -> Option<&'a Value> {
    let mut v = get(a, p[0])?;
    for k in &p[1..] {
        v = v.get(*k)?;
    }
    Some(v)
}

/// Form labels (CIT 0002 wording and the online form's) to answers. First match wins.
fn rule(label: &str) -> Option<(Kind, &'static [&'static str])> {
    let rules: &[(&str, Kind, &[&str])] = &[
        (
            r"unique client identifier|\buci\b|client id",
            Kind::Digits,
            &["uci"],
        ),
        (
            r"family name|last name|surname",
            Kind::Text,
            &["name", "family"],
        ),
        (r"given name|first name", Kind::Text, &["name", "given"]),
        (r"date of birth|birth date", Kind::Day, &["birth_date"]),
        (r"marital status", Kind::Text, &["marital_status"]),
        (
            r"date.*(became a )?permanent resident|became a permanent resident|pr date|date.*landing",
            Kind::Day,
            &["pr_date"],
        ),
        (r"social insurance|\bsin\b", Kind::Digits, &["taxes", "sin"]),
        (r"e-?mail", Kind::Text, &["contact", "email"]),
        ("PHONE", Kind::Phone, &["contact", "phone"]),
        (r"postal code", Kind::Code, &["contact", "postal_code"]),
        (
            r"language.*(service|correspond)",
            Kind::Text,
            &["service_language"],
        ),
        (r"city.*(apply|signed)|applying from", Kind::Text, &["city"]),
        (
            r"certificate (type|format)|type of certificate",
            Kind::Text,
            &["certificate"],
        ),
        (r"member of parliament|\bmp\b", Kind::Bool, &["consent_mp"]),
        (
            r"elections canada|register of electors",
            Kind::Bool,
            &["consent_electors"],
        ),
        (
            r"canada revenue agency|\bcra\b",
            Kind::Bool,
            &["taxes", "cra_consent"],
        ),
        (
            r"date.*sign|application date|signature date",
            Kind::Day,
            &["sign_date"],
        ),
    ];
    let m = |re: &str| Regex::new(&format!("(?i){re}")).unwrap().is_match(label);
    rules.iter().find_map(|(re, k, p)| {
        let hit = if *re == "PHONE" {
            m("telephone|phone") && !m(r"\b(type|ext|extension|country code)\b")
        } else {
            m(re)
        };
        hit.then_some((*k, *p))
    })
}

fn norm(s: &str) -> String {
    Regex::new(r"[\s.,-]+")
        .unwrap()
        .replace_all(&s.to_lowercase(), " ")
        .trim()
        .to_string()
}
fn digits(s: &str) -> String {
    s.chars().filter(char::is_ascii_digit).collect()
}
/// Same number, or one side leaves out a country code (at most 3 digits).
fn same_phone(x: &str, y: &str) -> bool {
    let (short, long) = if x.len() <= y.len() { (x, y) } else { (y, x) };
    short.len() >= 7 && long.ends_with(short) && long.len() - short.len() <= 3
}
fn yes(s: &str) -> Option<bool> {
    match as_bool(&Value::String(s.into())) {
        Value::Bool(b) => Some(b),
        _ => None,
    }
}
fn as_day(s: &str) -> Option<String> {
    let s = s.trim();
    [
        "%Y-%m-%d",
        "%Y/%m/%d",
        "%d/%m/%Y",
        "%B %d, %Y",
        "%b %d, %Y",
        "%d %B %Y",
    ]
    .iter()
    .find_map(|f| NaiveDate::parse_from_str(s, f).ok())
    .map(iso)
}

/// Compares each typed field with the answers. Never echoes a value: a screen may hold IDs.
pub fn judge_screen(fields: &[(String, String)], raw: &Answers) -> Vec<ScreenFinding> {
    let a = normalize(raw);
    let row = Regex::new(r"(?i)\b(other|previous|former|alias|row \d+)\b").unwrap();
    // Several values for one ID number in one call would let the caller guess it, so none of
    // them is compared.
    let id_path = |label: &str| match rule(label) {
        Some((_, p)) if !row.is_match(label) && (p == ["uci"] || p == ["taxes", "sin"]) => Some(p),
        _ => None,
    };
    let mut tried: Vec<(&[&str], String)> = fields
        .iter()
        .filter(|(_, v)| !v.trim().is_empty())
        .filter_map(|(l, v)| Some((id_path(l)?, digits(v))))
        .collect();
    tried.sort();
    tried.dedup();
    let guessed = |p: &[&str]| tried.iter().filter(|t| t.0 == p).count() > 1;
    fields
        .iter()
        .map(|(label, value)| {
            let out = |level, msg: String| ScreenFinding {
                label: label.clone(),
                level,
                msg,
            };
            // Rows of a list are not the main answer: check those by hand.
            let r = if row.is_match(label) {
                None
            } else {
                rule(label)
            };
            let Some((kind, p)) = r else {
                return out(
                    "UNKNOWN",
                    "no rule for this label: check it against the guide by hand".into(),
                );
            };
            let want = path(&a, p).filter(|v| v.as_str() != Some(""));
            let Some(want) = want else {
                return out(
                    "UNKNOWN",
                    "the answers file has no value for it: ask the owner".into(),
                );
            };
            if value.trim().is_empty() {
                return out("EMPTY", "the field is empty".into());
            }
            if id_path(label).is_some_and(guessed) {
                return out(
                    "MISMATCH",
                    "more than one value was given for one ID number: nothing was compared".into(),
                );
            }
            let w = js(Some(want));
            let same = match kind {
                Kind::Digits => digits(value) == digits(&w),
                Kind::Phone => same_phone(&digits(value), &digits(&w)),
                Kind::Code => {
                    let c = |s: &str| s.split_whitespace().collect::<String>().to_uppercase();
                    c(value) == c(&w)
                }
                Kind::Day => as_day(value).as_deref() == want.as_str(),
                Kind::Bool => want.as_bool().is_some_and(|b| yes(value) == Some(b)),
                Kind::Text => norm(value) == norm(&w),
            };
            if same {
                out("MATCH", "matches the answers".into())
            } else {
                out(
                    "MISMATCH",
                    format!("differs from the answers ({})", kind.name()),
                )
            }
        })
        .collect()
}
