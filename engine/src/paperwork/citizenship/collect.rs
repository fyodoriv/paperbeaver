//! Collectors for the citizenship answers (ported from sidequest
//! `citizenship-collect.ts`). Each turns one of the owner's own sources into
//! part of the answers: nomads.com trips, a LinkedIn export, the PR card and
//! passport zones, a language result, CRA pages, leases, a separation
//! agreement. All pure: text in, a partial answers map out. In a partial,
//! `Value::Null` removes a derived answer that no longer holds.

use super::answers::{
    Answers, count, country_name, get, is_day, iso, list, plus_days, police_countries, sfield,
    truthy, vday,
};
use super::draft::marked;
use chrono::{DateTime, Duration, Months, NaiveDate};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};

pub type Partial = Map<String, Value>;
pub type Row = Vec<(String, String)>;

pub(super) fn canada(c: Option<&str>) -> bool {
    matches!(
        c.map(|c| c.trim().to_lowercase()).as_deref(),
        Some("canada" | "ca" | "can")
    )
}
pub fn cell<'a>(r: &'a Row, k: &str) -> Option<&'a str> {
    r.iter().find(|(h, _)| h == k).map(|(_, v)| v.as_str())
}

/// RFC 4180 CSV to rows of (header, cell). A notes line above the header is skipped.
pub fn csv(text: &str) -> Vec<Row> {
    csv_numbered(text).into_iter().map(|(_, r)| r).collect()
}

/// The same rows with their row number in the file (the first line is row 1). A row with
/// more filled cells than the header keeps the extra ones under an empty name.
fn csv_numbered(text: &str) -> Vec<(usize, Row)> {
    csv_table(text)
        .rows
        .into_iter()
        .map(|r| (r.number, r.cells))
        .collect()
}

/// One CSV row and what its shape says.
struct Line {
    number: usize,
    cells: Row,
    /// A quote where the format allows none: cells or rows can be hidden in it.
    stray_quote: bool,
    /// Fewer cells than the header, or more filled ones.
    ragged: bool,
}

/// The header and the rows under it. `header` is None when no line has two filled cells.
struct Table {
    header: Option<(usize, Vec<String>, bool)>,
    rows: Vec<Line>,
    /// Lines with text above the header: the line number and its cells.
    above: Vec<(usize, Vec<String>)>,
}

fn csv_table(text: &str) -> Table {
    let t: Vec<char> = text.trim_start_matches('\u{feff}').chars().collect();
    let (mut rows, mut row, mut c, mut q) = (vec![], vec![], String::new(), false);
    let mut i = 0;
    let (mut stray, mut strays) = (false, vec![]);
    while i < t.len() {
        let ch = t[i];
        if q {
            if ch == '"' && t.get(i + 1) == Some(&'"') {
                c.push('"');
                i += 1;
            } else if ch == '"' {
                q = false;
                let after = t[i + 1..].iter().find(|c| **c != ' ' && **c != '\t');
                stray |= after.is_some_and(|c| !matches!(c, ',' | '\n' | '\r'));
            } else {
                c.push(ch);
            }
        } else if ch == '"' {
            stray |= !c.trim().is_empty();
            q = true;
        } else if ch == ',' {
            row.push(std::mem::take(&mut c));
        } else if ch == '\n' || ch == '\r' {
            if ch == '\r' && t.get(i + 1) == Some(&'\n') {
                i += 1;
            }
            row.push(std::mem::take(&mut c));
            rows.push(std::mem::take(&mut row));
            strays.push(std::mem::take(&mut stray));
        } else {
            c.push(ch);
        }
        i += 1;
    }
    if !c.is_empty() || !row.is_empty() {
        row.push(c);
        rows.push(row);
        strays.push(stray || q);
    }
    let Some(start) = rows
        .iter()
        .position(|r: &Vec<String>| r.iter().filter(|x| !x.trim().is_empty()).count() > 1)
    else {
        return Table {
            header: None,
            rows: vec![],
            above: vec![],
        };
    };
    let head: Vec<String> = rows[start].iter().map(|h| h.trim().to_string()).collect();
    let above = (0..start)
        .filter(|n| rows[*n].iter().any(|x| !x.trim().is_empty()))
        .map(|n| (n + 1, rows[n].clone()))
        .collect();
    // A spreadsheet can end every line with empty columns.
    let width = head.len() - head.iter().rev().take_while(|h| h.is_empty()).count();
    let lines = rows
        .iter()
        .enumerate()
        .skip(start + 1)
        .filter(|(_, r)| r.iter().any(|x| !x.trim().is_empty()))
        .map(|(n, r)| {
            let mut row: Row = head
                .iter()
                .enumerate()
                .map(|(i, h)| (h.clone(), r.get(i).map_or("", |x| x.trim()).to_string()))
                .collect();
            let extra = r.iter().skip(head.len()).map(|x| x.trim());
            row.extend(
                extra
                    .filter(|x| !x.is_empty())
                    .map(|x| (String::new(), x.to_string())),
            );
            let ragged = r.len() < width || r.iter().skip(width).any(|x| !x.trim().is_empty());
            Line {
                number: n + 1,
                cells: row,
                stray_quote: strays[n],
                ragged,
            }
        })
        .collect();
    Table {
        header: Some((start + 1, head, strays[start])),
        rows: lines,
        above,
    }
}

fn month_end(d: NaiveDate) -> NaiveDate {
    d.checked_add_months(Months::new(1)).unwrap_or(d) - Duration::days(1)
}

/// A day from the many ways sources write one. `end` picks the last day of a month or year.
pub fn day(s: &str, end: bool) -> Option<String> {
    let v = s.trim();
    if v.is_empty() {
        return None;
    }
    for f in ["%Y-%m-%d", "%Y/%m/%d", "%B %d, %Y", "%d %B %Y"] {
        if let Ok(d) = NaiveDate::parse_from_str(v, f) {
            return Some(iso(d));
        }
    }
    let first = NaiveDate::parse_from_str(&format!("1 {v}"), "%d %B %Y")
        .or_else(|_| NaiveDate::parse_from_str(&format!("{v}-01"), "%Y-%m-%d"));
    if let Ok(d) = first {
        return Some(iso(if end { month_end(d) } else { d }));
    }
    if v.len() == 4 && v.bytes().all(|c| c.is_ascii_digit()) {
        return Some(format!("{v}-{}", if end { "12-31" } else { "01-01" }));
    }
    None
}
/// A day from a JSON value: text, or epoch seconds (nomads.com `epoch_start`).
pub fn day_value(v: Option<&Value>, end: bool) -> Option<String> {
    match v? {
        Value::String(s) => day(s, end),
        Value::Number(n) => DateTime::from_timestamp(n.as_i64()?, 0).map(|t| iso(t.date_naive())),
        _ => None,
    }
}

// ---- nomads.com ----

#[derive(Debug, Clone, PartialEq)]
pub struct Stay {
    pub from: String,
    pub to: String,
    pub city: Option<String>,
    pub country: String,
}

/// A whole day only. A month, a year or "present" would have to be guessed.
fn full_day(v: Option<&Value>) -> Option<String> {
    let d = match v? {
        Value::String(s) => ["%Y-%m-%d", "%Y/%m/%d", "%B %d, %Y", "%d %B %Y"]
            .iter()
            .find_map(|f| NaiveDate::parse_from_str(s.trim(), f).ok())
            .map(iso),
        x => day_value(Some(x), false),
    }?;
    ("1900".."2101").contains(&d.as_str()).then_some(d)
}

/// A row that is not read, with the days that could be read from it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Unread {
    /// Where the row is and why it is not read.
    pub note: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    #[serde(default)]
    pub country: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub city: String,
    /// Fingerprint of the row's cells: the same row in another run or place.
    pub id: String,
}

/// The same row always gives the same id (FNV-1a), unlike `draft::mark`, which needs the
/// vault key and differs on each call. Not secret: hash only rows of travel, homes, jobs and
/// schools, never an ID number. The id is kept in the sealed draft and is never printed.
fn row_id(v: &Value) -> String {
    fingerprint(serde_json::to_string(v).unwrap_or_default().as_bytes())
}

fn fingerprint(bytes: &[u8]) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")[..12].to_string()
}

/// A problem with a whole file. Its id holds the content, so a `put` answers only the file
/// as it was: another bad file at the same path is open again.
pub fn whole_file(note: String, content: &[u8]) -> Unread {
    Unread {
        id: row_id(&json!([note, fingerprint(content)])),
        note,
        ..Unread::default()
    }
}

/// What a nomads file gives: the stays, each row that is not read (any of them could be an
/// absence), and one note for each stay in Canada read by its start day alone.
#[derive(Debug, Default)]
pub struct Nomads {
    pub stays: Vec<Stay>,
    pub unread: Vec<Unread>,
    pub noted: Vec<String>,
}

/// nomads.com trips: the profile JSON (`{trips: [...]}` or a list) or a CSV export.
pub fn parse_nomads(text: &str) -> Result<Nomads, String> {
    let t = text.trim();
    let mut unread: Vec<Unread> = vec![];
    let broken = |note: String, row: &Map<String, Value>| Unread {
        note,
        id: row_id(&Value::Object(row.clone())),
        ..Unread::default()
    };
    // Rows with more cells than the header.
    let mut shifted_rows: Vec<String> = vec![];
    // (where the row is in the file, its fields)
    let items: Vec<(String, Map<String, Value>)> = if t.starts_with('{') || t.starts_with('[') {
        let j: Value = serde_json::from_str(t).map_err(|e| format!("nomads: not JSON: {e}"))?;
        let arr = if j.is_array() {
            j
        } else {
            j.get("trips")
                .or_else(|| j.get("data"))
                .cloned()
                .unwrap_or(json!([]))
        };
        let mut items = vec![];
        for (i, x) in arr.as_array().into_iter().flatten().enumerate() {
            let at = format!("entry {}", i + 1);
            match x.as_object() {
                Some(o) => items.push((at, o.clone())),
                None => unread.push(Unread {
                    note: format!("{at} (not a trip)"),
                    id: row_id(x),
                    ..Unread::default()
                }),
            }
        }
        items
    } else {
        let mut items = vec![];
        // Not `t`: the row numbers count every line of the file.
        for (n, r) in csv_numbered(text) {
            let at = format!("row {n}");
            // A stray quote pulls the next rows into one cell; extra cells mean shifted ones.
            // A cell that swallowed lines hides rows: no day of this one settles it.
            let swallowed = r.iter().any(|(_, v)| v.contains(['\n', '\r']));
            let shifted = r.iter().any(|(k, _)| k.is_empty());
            let o: Map<String, Value> = r.into_iter().map(|(k, v)| (k, Value::String(v))).collect();
            if swallowed {
                unread.push(broken(
                    format!("{at} (the columns or quotes are broken)"),
                    &o,
                ));
            } else if shifted {
                shifted_rows.push(at.clone());
            }
            items.push((at, o));
        }
        items
    };
    let pick = |o: &Map<String, Value>, re: &str| {
        let re = Regex::new(&format!("(?i)^({re})$")).unwrap();
        // The site's own CSV export writes "Arrival date", with a space.
        o.iter()
            .find(|(k, _)| re.is_match(&k.trim().replace(' ', "_")))
            .map(|(_, v)| v.clone())
    };
    let (mut out, mut noted) = (vec![], vec![]);
    for (at, o) in &items {
        let from = full_day(
            pick(
                o,
                r"date_?start|start(_?date)?|from|arrival(_?date)?|check_?in|epoch_?start",
            )
            .as_ref(),
        );
        let to = full_day(
            pick(
                o,
                r"date_?end|end(_?date)?|to|departure(_?date)?|check_?out|epoch_?end",
            )
            .as_ref(),
        );
        let text = |v: Option<Value>| match v {
            Some(Value::String(s)) => s.trim().to_string(),
            Some(Value::Null) | None => String::new(),
            Some(x) => x.to_string(),
        };
        let country = text(pick(o, "country(_name)?"));
        let city = Some(text(pick(o, "place|city|place_name|location"))).filter(|c| !c.is_empty());
        let row = |note: String| Unread {
            from: from.clone(),
            to: to.clone(),
            country: country.clone(),
            city: city.clone().unwrap_or_default(),
            ..broken(note, o)
        };
        if shifted_rows.contains(at) {
            // Its country is in doubt too.
            unread.push(Unread {
                country: String::new(),
                ..row(format!("{at} (the columns or quotes are broken)"))
            });
        }
        // Canada is never an absence. An open stay there keeps its known start day, so that
        // day stays counted; no end day is guessed.
        if let Some(from) = from.as_ref().filter(|_| canada(Some(&country)))
            && to.as_ref().is_none_or(|to| to < from)
        {
            noted.push(format!(
                "{at} (Canada, no usable end date: only its start day is used)"
            ));
            out.push(Stay {
                from: from.clone(),
                to: from.clone(),
                city,
                country,
            });
            continue;
        }
        let why = match (from.clone(), to.clone()) {
            (None, _) => "no full start date",
            (_, None) => "no full end date",
            _ if country.is_empty() => "no country",
            (Some(from), Some(to)) if to < from => "ends before it starts",
            (Some(from), Some(to)) => {
                out.push(Stay {
                    from,
                    to,
                    city,
                    country,
                });
                continue;
            }
        };
        unread.push(row(format!("{at} ({why})")));
    }
    out.sort_by(|a, b| a.from.cmp(&b.from));
    Ok(Nomads {
        stays: out,
        unread,
        noted,
    })
}

fn ndays(a: &str, b: &str) -> i64 {
    let p = |s: &str| NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap_or_default();
    (p(b) - p(a)).num_days()
}

/// Absences from Canada: back-to-back stays abroad are one trip. `country` names every
/// country in the trip; `stays` keeps each one for police certificates.
pub fn trips_from_stays(stays: &[Stay]) -> Vec<Value> {
    struct T {
        left: String,
        returned: String,
        stays: Vec<(String, String, String)>,
        gap_joined: bool,
    }
    let mut trips: Vec<T> = vec![];
    for s in stays.iter().filter(|s| !canada(Some(&s.country))) {
        if let Some(last) = trips.last_mut() {
            let gap = ndays(&last.returned, &s.from);
            // A stay in Canada between splits them; with no record between, a gap of up to
            // 2 days is travel between countries (`answers` warns until the owner checks).
            // A 2-day gap has a whole day in it: a Canada stay touching that day splits too.
            let in_canada = stays.iter().any(|c| {
                canada(Some(&c.country))
                    && ((c.from >= last.returned && c.to <= s.from)
                        || (gap > 1 && c.from < s.from && c.to > last.returned))
            });
            if gap <= 2 && !in_canada {
                last.gap_joined |= gap == 2;
                if s.to > last.returned {
                    last.returned = s.to.clone();
                }
                last.stays
                    .push((s.country.clone(), s.from.clone(), s.to.clone()));
                continue;
            }
        }
        trips.push(T {
            left: s.from.clone(),
            returned: s.to.clone(),
            stays: vec![(s.country.clone(), s.from.clone(), s.to.clone())],
            gap_joined: false,
        });
    }
    trips
        .into_iter()
        .map(|t| {
            let mut names: Vec<&str> = vec![];
            for (c, _, _) in &t.stays {
                if !names.contains(&c.as_str()) {
                    names.push(c);
                }
            }
            let mut trip = json!({
                "left": t.left,
                "returned": t.returned,
                "country": names.join(", "),
                "stays": t.stays.iter().map(|(c, f, to)| json!({"country": c, "from": f, "to": to})).collect::<Vec<_>>(),
            });
            // `answers` names these trips: the gap was read as travel.
            if t.gap_joined {
                trip["gap_joined"] = Value::Bool(true);
            }
            trip
        })
        .collect()
}

/// Days in Canada before PR, from stays in Canada (status: the owner confirms it).
pub fn temp_from_stays(stays: &[Stay], pr: &str) -> Vec<Value> {
    stays
        .iter()
        .filter(|s| canada(Some(&s.country)) && s.from.as_str() < pr)
        .map(|s| {
            let to = if s.to.as_str() < pr {
                s.to.clone()
            } else {
                plus_days(pr, -1)
            };
            json!({"from": s.from, "to": to, "status": "visitor"})
        })
        .collect()
}

// ---- Lists read row by row: leases and LinkedIn ----

/// The columns of one table and how its dates are read.
struct Spec {
    /// The start and end columns, each with the names it may have.
    start: &'static [&'static str],
    end: &'static [&'static str],
    /// Columns that must be there besides the two dates.
    more: &'static [&'static [&'static str]],
    /// Columns of free text, which may hold a line break.
    free: &'static [&'static str],
    /// The export writes months and years; elsewhere a date is a whole day.
    months: bool,
    /// An empty end cell means "still there".
    blank_end_is_present: bool,
    /// Columns that are read, each with other spellings of its name that are not.
    also: &'static [(&'static [&'static str], &'static str)],
}

const LEASES: Spec = Spec {
    start: &["from", "From"],
    end: &["to", "To"],
    more: &[&["country", "Country"]],
    free: &[],
    months: false,
    blank_end_is_present: false,
    also: &[
        (
            &["address", "Address"],
            "street streetaddress streetname streetnumber street2 address1 address2 addressline1 \
             addressline2 unit unitnumber apt aptnumber apartment apartmentnumber suite",
        ),
        (&["city", "City"], "town"),
        (
            &["postal_code", "Postal"],
            "postalcode postalcode2 postcode zip zipcode",
        ),
        (&["province", "Province", "state", "State"], ""),
    ],
};
const POSITIONS: Spec = Spec {
    start: &["Started On"],
    end: &["Finished On"],
    more: &[],
    free: &["Description"],
    months: true,
    blank_end_is_present: true,
    also: &[
        (&["Company Name"], "company employer organization"),
        (&["Title"], "jobtitle position"),
        (&["Location"], "city country address"),
    ],
};
const EDUCATION: Spec = Spec {
    start: &["Start Date"],
    end: &["End Date"],
    more: &[],
    free: &["Notes", "Activities"],
    months: true,
    blank_end_is_present: false,
    also: &[(&["School Name"], "school"), (&["Degree Name"], "degree")],
};

fn any_cell<'a>(r: &'a Row, names: &[&str]) -> &'a str {
    names.iter().find_map(|n| cell(r, n)).unwrap_or("")
}

/// The days of a row, or why the row is not read. Nothing is guessed.
fn row_days(line: &Line, spec: &Spec) -> Result<(String, String), &'static str> {
    let hidden = line
        .cells
        .iter()
        .any(|(k, v)| v.contains(['\n', '\r']) && !spec.free.contains(&k.as_str()));
    if line.stray_quote || line.ragged || hidden {
        return Err("the columns or quotes are broken");
    }
    let read = |v: &str, end: bool| {
        if spec.months {
            day(v, end).filter(|d| ("1900".."2101").contains(&d.as_str()))
        } else {
            full_day(Some(&Value::String(v.to_string())))
        }
    };
    let from = read(any_cell(&line.cells, spec.start), false).ok_or("no start date it can read")?;
    let end = any_cell(&line.cells, spec.end);
    let to = if end.eq_ignore_ascii_case("present") || (end.is_empty() && spec.blank_end_is_present)
    {
        "present".to_string()
    } else {
        read(end, true).ok_or("no end date it can read")?
    };
    if to != "present" && to < from {
        return Err("ends before it starts");
    }
    if spec
        .more
        .iter()
        .any(|c| any_cell(&line.cells, c).is_empty())
    {
        return Err("no country");
    }
    Ok((from, to))
}

fn not_read(note: String, cells: &Row) -> Unread {
    Unread {
        id: row_id(&json!([note, cells])),
        note,
        ..Unread::default()
    }
}

/// A heading as two columns are compared: without case, spaces and signs.
fn flat(heading: &str) -> String {
    let letters = heading.chars().filter(|c| c.is_alphanumeric());
    let flat: String = letters.flat_map(char::to_lowercase).collect();
    if flat.is_empty() {
        heading.to_string()
    } else {
        flat
    }
}

/// Why the cells of a row with good days cannot be trusted. A value under another spelling
/// of a column would be dropped without a word, and a comma without quotes moves the cells.
fn row_cells(row: &Row, spec: &Spec) -> Option<String> {
    let needed = [spec.start, spec.end];
    let needed = needed.iter().chain(spec.more).map(|names| (*names, ""));
    for (names, other) in spec.also.iter().copied().chain(needed) {
        // A second column that says the same is fine.
        let same = |v: &str| plain_value(names[0], v).replace(' ', "");
        let read = same(any_cell(row, names));
        let like = |h: &str| {
            other.split_whitespace().any(|o| o == h) || names.iter().any(|n| flat(n) == h)
        };
        let extra = |(h, v): &&(String, String)| !v.is_empty() && like(&flat(h)) && same(v) != read;
        if let Some((h, _)) = row.iter().find(extra) {
            return Some(format!(
                "the column {h:?} is not read: put its value in the one column {}",
                names[0]
            ));
        }
    }
    let digit = |name: &str| any_cell(row, &[name]).chars().any(|c| c.is_ascii_digit());
    let postal = any_cell(row, &["postal_code", "Postal"]);
    let no_code = ["n/a", "na", "none"].contains(&postal.to_lowercase().as_str());
    let word =
        postal.chars().any(char::is_alphabetic) && !postal.chars().any(|c| c.is_ascii_digit());
    if !spec.more.is_empty() && word && !no_code {
        return Some("the postal code has no digit: leave the cell empty, or put quotes around a cell with a comma".into());
    }
    if !spec.more.is_empty() && (digit("country") || digit("Country")) {
        return Some("the country has a digit: put quotes around a cell with a comma".into());
    }
    None
}

/// Every row of one file, either with its days or in `unread` with the file and the reason.
fn rows_of(
    file: &str,
    text: &str,
    spec: &Spec,
    unread: &mut Vec<Unread>,
) -> Vec<(usize, Row, String, String)> {
    let table = csv_table(text);
    let Some((at, head, stray)) = table.header else {
        if !text.trim_start_matches('\u{feff}').trim().is_empty() {
            let note = format!("{file} (no line of column names it can read)");
            unread.push(whole_file(note, text.as_bytes()));
        }
        return vec![];
    };
    let has = |names: &[&str]| head.iter().filter(|h| names.contains(&h.as_str())).count() == 1;
    let known = has(spec.start) && has(spec.end) && spec.more.iter().all(|c| has(c));
    if !known || stray {
        // The line of column names can be a row of a file that has none.
        let needs: Vec<&str> = [spec.start, spec.end]
            .iter()
            .chain(spec.more)
            .map(|c| c[0])
            .collect();
        let note = format!(
            "{file} row {at} (it needs the columns {})",
            needs.join(", ")
        );
        unread.push(whole_file(note, text.as_bytes()));
    }
    // A row above the column names is a row too.
    for (n, cells) in table.above {
        let note = format!("{file} row {n} (a line above the column names)");
        unread.push(Unread {
            id: row_id(&json!([note, cells])),
            note,
            ..Unread::default()
        });
    }
    let mut out = vec![];
    for line in table.rows {
        let days = if known && !stray {
            row_days(&line, spec).map_err(str::to_string)
        } else {
            Err("its columns are not known".to_string())
        };
        let days = days.and_then(|d| row_cells(&line.cells, spec).map_or(Ok(d), Err));
        match days {
            Ok((from, to)) => out.push((line.number, line.cells, from, to)),
            Err(why) => {
                let note = format!("{file} row {} ({why})", line.number);
                unread.push(not_read(note, &line.cells));
            }
        }
    }
    out
}

/// What one lease or LinkedIn file gave.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FileRead {
    /// The full path. It can be private: it stays in the sealed draft.
    pub path: String,
    /// `leases` or `linkedin`.
    pub kind: String,
    /// Each readable row, with its row number.
    #[serde(default)]
    pub rows: Vec<Saved>,
    #[serde(default)]
    pub unread: Vec<Unread>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Saved {
    pub row: usize,
    pub entry: Value,
    /// Each filled column of a lease row that was not read, by its compared name: the heading
    /// and a fingerprint of the cell, never the cell.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub other: BTreeMap<String, (String, String)>,
}

/// The `_files` ledger.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Ledger {
    /// One record for each file read, by kind and full path.
    read: Vec<FileRead>,
    /// Per answer: the rows a `put` answered.
    put: BTreeMap<String, BTreeSet<String>>,
    /// Per answer: the list an older version saved, which kept no record of the files.
    older: BTreeMap<String, Vec<Value>>,
    /// Lists whose record was damaged or gone: they block until a `put`.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    lost: BTreeSet<String>,
    /// Per answer: saved rows that a later read took out of the list.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    gone: BTreeMap<String, Vec<Value>>,
    /// Per answer: what a `put` answered before a `restore` went back past it.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    taken: BTreeMap<String, BTreeSet<String>>,
}

/// (the answer, the collect kind, what a row is)
const LISTS: [(&str, &str, &str); 2] = [
    ("addresses", "leases", "a home"),
    ("activities", "linkedin", "a job or a school"),
];

/// The draft's own record. None when it is damaged, gone, or never written (a `main` draft).
fn readable(a: &Answers) -> Option<Ledger> {
    serde_json::from_value(a.get("_files")?.clone()).ok()
}

/// Reads `_files`. It fails closed: a damaged record, or one that is gone while `_files_for`
/// still says there was one, marks its lists as lost. With both keys gone nothing is known.
fn ledger(a: &Answers) -> Ledger {
    let had = a.get("_files_for");
    if let Some(l) = readable(a) {
        return l;
    }
    let mut lost: BTreeSet<String> = had
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|x| x.as_str().map(str::to_string))
        .collect();
    if lost.is_empty() && (a.contains_key("_files") || had.is_some()) {
        lost = LISTS.iter().map(|x| x.0.to_string()).collect();
    }
    Ledger {
        lost,
        ..Ledger::default()
    }
}

/// Writes the record whenever there is or was one, also when it becomes empty. `_files_for`
/// names the lists it holds something for.
fn set_ledger(a: &mut Answers, l: &Ledger) {
    let held: Vec<&str> = LISTS
        .iter()
        .filter(|(answer, kind, _)| {
            has_records(l, kind)
                || l.put.contains_key(*answer)
                || l.older.contains_key(*answer)
                || l.lost.contains(*answer)
                || l.gone.contains_key(*answer)
        })
        .map(|x| x.0)
        .collect();
    if held.is_empty() && !a.contains_key("_files") && !a.contains_key("_files_for") {
        return;
    }
    a.insert("_files".into(), json!(l));
    if held.is_empty() {
        a.remove("_files_for");
    } else {
        a.insert("_files_for".into(), json!(held));
    }
}

fn base_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

/// The same home, job or school, however it is spaced or capitalised.
fn row_key(entry: &Value) -> String {
    let plain: BTreeMap<&String, String> = entry
        .as_object()
        .into_iter()
        .flatten()
        .map(|(k, v)| (k, norm(v.as_str().unwrap_or(&v.to_string()))))
        .collect();
    serde_json::to_string(&plain).unwrap_or_default()
}

fn norm(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Is this row in the saved list? A list entry may leave out the street, city or organization.
fn in_list(list: &[Value], row: &Value) -> bool {
    list.iter().any(|e| {
        row.as_object().into_iter().flatten().all(|(k, v)| {
            let want = plain_value(k, v.as_str().unwrap_or(""));
            let got = e.get(k).and_then(Value::as_str).map(|g| plain_value(k, g));
            match k.as_str() {
                "postal_code" => true,
                "address" | "city" | "province" | "organization" => {
                    got.is_none_or(|g| g.is_empty() || g == want)
                }
                _ => got.unwrap_or_default() == want,
            }
        })
    })
}

/// The same home (country, street, city) or the same job or school (employer), whatever
/// the days and the postal code. A part that one row leaves out does not tell them apart.
fn same_place(a: &Value, b: &Value) -> bool {
    let get = |v: &Value, k: &str| plain_value(k, v.get(k).and_then(Value::as_str).unwrap_or(""));
    let fits = |k| {
        let (x, y) = (get(a, k), get(b, k));
        x.is_empty() || y.is_empty() || x == y
    };
    if a.get("what").is_none() {
        return get(a, "country") == get(b, "country") && fits("address") && fits("city");
    }
    let study = |v| get(v, "what").starts_with("study");
    let (x, y) = (get(a, "organization"), get(b, "organization"));
    study(a) == study(b)
        && if x.is_empty() || y.is_empty() {
            get(a, "what") == get(b, "what")
        } else {
            x == y
        }
}

/// A street with its short words written out, so that "St." and "Street" are one. A short
/// word counts only where a street name ends, so "St" in "St Clair" or "St. John" stays.
fn long_form(street: &str) -> String {
    let mut out: Vec<&str> = vec![];
    for part in street.split(',') {
        let words: Vec<&str> = part.split([' ', '.']).filter(|w| !w.is_empty()).collect();
        for (i, &word) in words.iter().enumerate() {
            let named = i > 0 && !words[i - 1].chars().all(|c| c.is_ascii_digit());
            let ends = named
                && words.get(i + 1).is_none_or(|n| {
                    let after = [
                        "n", "s", "e", "w", "nw", "ne", "sw", "se", "north", "south", "east",
                        "west", "apt", "unit", "suite",
                    ];
                    after.contains(n) || n.starts_with(|c: char| c.is_ascii_digit() || c == '#')
                });
            out.push(match word {
                "st" if ends => "street",
                "rd" if ends => "road",
                "ave" | "av" if ends => "avenue",
                "blvd" if ends => "boulevard",
                "dr" if ends => "drive",
                "apt" => "apartment",
                w => w,
            });
        }
    }
    out.join(" ")
}

/// Each short form of a province, so that "ON" and "Ontario" are one.
const PROVINCES: &str = "ab=alberta,bc=british columbia,mb=manitoba,nb=new brunswick,\
    nl=newfoundland and labrador,ns=nova scotia,nt=northwest territories,nu=nunavut,on=ontario,\
    pe=prince edward island,qc=quebec,sk=saskatchewan,yt=yukon";

/// The parts a row may leave out and still be the same home.
const OPTIONAL: [&str; 2] = ["postal_code", "province"];

/// One value as homes are compared: spelling, spacing and country codes do not count.
fn plain_value(key: &str, v: &str) -> String {
    match key {
        "address" => long_form(&norm(v)),
        "country" => country_name(v),
        "postal_code" => norm(v).replace(' ', ""),
        "province" => {
            let v = norm(v);
            let mut pairs = PROVINCES.split(',').filter_map(|p| p.split_once('='));
            pairs.find(|p| p.0 == v).map_or(v, |p| p.1.to_string())
        }
        _ => norm(v),
    }
}

/// A row as it is compared: without the optional parts.
fn home_key(entry: &Value) -> String {
    let plain: BTreeMap<&String, String> = entry
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(k, _)| !OPTIONAL.contains(&k.as_str()))
        .map(|(k, v)| (k, plain_value(k, v.as_str().unwrap_or(&v.to_string()))))
        .collect();
    serde_json::to_string(&plain).unwrap_or_default()
}

/// An optional part of a row as it is compared, empty when the row leaves it out.
fn part(entry: &Value, key: &str) -> String {
    plain_value(key, sfield(entry, key).unwrap_or(""))
}

/// One row written two ways: nothing filled in either differs, and one of them says all
/// that the other says, so keeping it loses nothing.
fn twins(a: &Value, b: &Value) -> bool {
    let covers = |x, y| {
        OPTIONAL.iter().all(|k| {
            let want = part(y, k);
            want.is_empty() || part(x, k) == want
        })
    };
    home_key(a) == home_key(b) && (covers(a, b) || covers(b, a))
}

/// Do the days of two rows share at least one day? "present" sorts after every day.
fn overlap(a: &Value, b: &Value) -> bool {
    let get = |v, k| sfield(v, k).unwrap_or("");
    get(a, "from") <= get(b, "to") && get(b, "from") <= get(a, "to")
}

/// Pairs of rows from two files that give one home or job in two ways: neither file has the
/// other's row, so the engine does not choose. A `put` answers the rows it saw.
fn disagreements(l: &Ledger, saved: &[Value], answer: &str, kind: &str) -> Vec<String> {
    let answered = l.put.get(answer);
    let done = |k: &String| answered.is_some_and(|s| s.contains(k));
    let listed = |r: &Saved| saved.iter().any(|e| twins(e, &r.entry));
    // One row ends on the day the next one starts: a move, not two accounts of one time.
    let next = |a: &Value, b: &Value| {
        let get = |v, k| sfield(v, k).unwrap_or("");
        get(a, "to") == get(b, "from")
            && get(a, "from") < get(b, "from")
            && get(a, "to") < get(b, "to")
    };
    let files: Vec<(&str, Vec<(String, &Saved)>)> = l
        .read
        .iter()
        .filter(|f| f.kind == kind)
        .map(|f| {
            let rows = f.rows.iter().map(|r| (row_key(&r.entry), r)).collect();
            (base_name(&f.path), rows)
        })
        .collect();
    let keys: Vec<BTreeSet<&String>> = files
        .iter()
        .map(|f| f.1.iter().map(|r| &r.0).collect())
        .collect();
    // The days, then what else differs, so the two rows never read the same.
    let row = |name: &str, r: &Saved, other: &Saved| {
        let get = |x: &Saved, k: &str| sfield(&x.entry, k).unwrap_or("").to_string();
        let mut said = format!("{} to {}", get(r, "from"), get(r, "to"));
        let both = [r, other].into_iter().filter_map(|x| x.entry.as_object());
        let keys: BTreeSet<&String> = both.flat_map(Map::keys).collect();
        for k in keys.into_iter().filter(|k| *k != "from" && *k != "to") {
            match get(r, k) {
                v if norm(&v) == norm(&get(other, k)) => {}
                v if v.is_empty() => said += &format!(", no {k}"),
                v => said += &format!(", {k} {v:?}"),
            }
        }
        format!("{name} row {} ({said})", r.row)
    };
    let mut out = vec![];
    for (i, (first, rows)) in files.iter().enumerate() {
        for (j, (second, others)) in files.iter().enumerate().skip(i + 1) {
            let alone = |r: &Saved, k: &String, theirs: &[(String, &Saved)], at: usize| {
                !keys[at].contains(k) && !theirs.iter().any(|t| twins(&r.entry, &t.1.entry))
            };
            for (k, r) in rows.iter().filter(|x| alone(x.1, &x.0, others, j)) {
                for (m, s) in others.iter().filter(|x| alone(x.1, &x.0, rows, i)) {
                    if (done(k) && (done(m) || listed(s)))
                        || (done(m) && listed(r))
                        || next(&r.entry, &s.entry)
                        || next(&s.entry, &r.entry)
                        || !same_place(&r.entry, &s.entry)
                        || !overlap(&r.entry, &s.entry)
                    {
                        continue;
                    }
                    out.push(format!("{} and {}", row(first, r, s), row(second, s, r)));
                }
            }
        }
    }
    out
}

/// What a `put` answers for one cell: the home and its days, the column and the value.
fn cell_key(row: &Saved, column: &str, print: &str) -> String {
    format!("cell {} {column} {print}", home_key(&row.entry))
}

/// Pairs of rows, in one file or two, that are one home with the same days but fill a column
/// that is not read with other values, which no `put` has seen.
fn cell_disagreements(l: &Ledger, answer: &str, kind: &str) -> Vec<String> {
    let done = |k: String| l.put.get(answer).is_some_and(|s| s.contains(&k));
    let files = l.read.iter().filter(|f| f.kind == kind);
    let rows: Vec<(&str, &Saved)> = files
        .flat_map(|f| f.rows.iter().map(|r| (base_name(&f.path), r)))
        .collect();
    let mut out = vec![];
    for (i, (first, a)) in rows.iter().enumerate() {
        for (second, b) in &rows[i + 1..] {
            let mut headings = vec![];
            for (column, (heading, x)) in &a.other {
                let seen = |v| done(cell_key(a, column, v));
                if let Some((_, y)) = b.other.get(column)
                    && x != y
                    && !(seen(x) && seen(y))
                {
                    headings.push(heading.as_str());
                }
            }
            if !headings.is_empty() && twins(&a.entry, &b.entry) {
                let (days, headings) = (days(&a.entry), headings.join(", "));
                let (x, y) = (a.row, b.row);
                out.push(format!(
                    "{first} row {x} and {second} row {y} ({days}, {headings})"
                ));
            }
        }
    }
    out
}

fn open_key(path: &str, id: &str) -> String {
    format!("{path} {id}")
}

/// One order, however the files were collected.
fn sort_files(l: &mut Ledger) {
    l.read
        .sort_by(|a, b| (&a.kind, &a.path).cmp(&(&b.kind, &b.path)));
}

fn has_records(l: &Ledger, kind: &str) -> bool {
    l.read.iter().any(|f| f.kind == kind)
}

fn from_reader(a: &Answers, answer: &str, kind: &str) -> bool {
    a.get("_sources").and_then(|s| sfield(s, answer)) == Some(kind)
}

/// Before the first record of a kind: keeps the list an older version saved.
fn keep_older(a: &Answers, l: &mut Ledger, answer: &str, kind: &str) {
    if !has_records(l, kind) && from_reader(a, answer, kind) {
        l.older
            .entry(answer.to_string())
            .or_insert_with(|| list(a, answer).to_vec());
    }
}

fn add_unread(into: &mut Vec<Unread>, more: &[Unread]) {
    for u in more {
        if !into.iter().any(|x| x.id == u.id) {
            into.push(u.clone());
        }
    }
}

/// Records what a collect read. A file replaces only its own rows, and a file with no
/// readable row replaces nothing. Returns every saved row of the kind, each once, newest
/// first: the list to save.
pub fn record(next: &mut Answers, kind: &str, files: &[FileRead]) -> Vec<Value> {
    let Some((answer, ..)) = LISTS.iter().find(|x| x.1 == kind) else {
        return vec![];
    };
    let mut l = ledger(next);
    for f in files {
        let at = l
            .read
            .iter()
            .position(|x| x.kind == kind && x.path == f.path);
        let nothing = f.rows.is_empty() && f.unread.is_empty();
        match at {
            Some(i) if !f.rows.is_empty() => l.read[i] = f.clone(),
            Some(i) => add_unread(&mut l.read[i].unread, &f.unread),
            None if !nothing => {
                keep_older(next, &mut l, answer, kind);
                l.read.push(f.clone());
            }
            None => {}
        }
    }
    sort_files(&mut l);
    set_ledger(next, &l);
    let mut rows: BTreeMap<String, Value> = BTreeMap::new();
    for r in l
        .read
        .iter()
        .filter(|f| f.kind == kind)
        .flat_map(|f| &f.rows)
    {
        rows.entry(row_key(&r.entry))
            .or_insert_with(|| r.entry.clone());
    }
    let mut rows: Vec<Value> = rows.into_values().collect();
    // One row for twins: the one that says the most.
    rows.sort_by_key(|r| OPTIONAL.iter().filter(|k| part(r, k).is_empty()).count());
    let mut once: Vec<Value> = vec![];
    for r in rows {
        if !once.iter().any(|x| twins(x, &r)) {
            once.push(r);
        }
    }
    once.sort_by(|a, b| sfield(b, "from").cmp(&sfield(a, "from")));
    once
}

/// A contact file that reads fine holds no rows: it empties the record of its earlier
/// failure. The empty record stays, so that no older version brings the failure back.
pub fn forget(next: &mut Answers, kind: &str, paths: &[String]) {
    let mut l = ledger(next);
    let mut changed = false;
    for f in &mut l.read {
        if f.kind == kind && paths.contains(&f.path) && !f.unread.is_empty() {
            f.unread.clear();
            changed = true;
        }
    }
    if changed {
        set_ledger(next, &l);
    }
}

/// In a list's answered set: the damaged record. No row key or open key looks like it.
const LOST: &str = "lost";

/// In a list's answered set: one row of an older version's list.
fn older_key(entry: &Value) -> String {
    format!("older {}", row_key(entry))
}

/// A `put` of a list answers every row read until now. It marks the rows and notes: it
/// removes none, so a `restore` to a draft without this `put` opens them again.
pub fn settle_rows(next: &mut Answers, put: &[String]) {
    let mut l = ledger(next);
    for (answer, kind, _) in LISTS {
        if !put.iter().any(|k| k == answer) {
            continue;
        }
        let mut answered = BTreeSet::new();
        for f in l.read.iter().filter(|f| f.kind == kind) {
            answered.extend(f.rows.iter().map(|r| row_key(&r.entry)));
            for r in &f.rows {
                answered.extend(r.other.iter().map(|(c, (_, v))| cell_key(r, c, v)));
            }
            answered.extend(f.unread.iter().map(|u| open_key(&f.path, &u.id)));
        }
        if l.lost.contains(answer) {
            answered.insert(LOST.to_string());
        }
        answered.extend(l.older.get(answer).into_iter().flatten().map(older_key));
        answered.extend(l.gone.get(answer).into_iter().flatten().map(gone_key));
        l.put.insert(answer.to_string(), answered);
    }
    set_ledger(next, &l);
}

/// `restore` takes back the answers, and which rows the older draft's own `put` answered.
/// The record of the files is a fact about the files, so it only moves forward: the current
/// one is kept whole, and two readings of one path are never mixed.
pub fn keep_rows(current: &Answers, restored: &mut Answers) {
    let theirs = ledger(restored);
    let mut l = match readable(current) {
        // Case 1: `current` has a readable record. It is the draft's own, so it holds the
        // newest readings. When the draft was damaged or gone, `restore` passes the newest
        // kept version: it can miss the last reads, so `restore` says to collect again.
        Some(now) => now,
        // Case 2: `current` has no record that can be read (it is damaged, and its `lost`
        // stays) or `main` wrote it. Only then is the restored draft's record used.
        None => {
            let mut l = theirs.clone();
            l.lost.extend(ledger(current).lost);
            l
        }
    };
    // What a draft has and no file gave stays named: its notes, and its whole list when an
    // older version wrote it and so kept no record of the files.
    let now = ledger(current);
    for (draft, of) in [(current, &now), (&*restored, &theirs)] {
        note_older(&mut l, draft, of);
        for (answer, ..) in LISTS {
            add_rows(&mut l.gone, answer, notes(of, answer));
        }
    }
    // A damaged record or a removed row stays answered only if the current draft answered it
    // too: an older `put` did not see what happened after it. A new damage takes `taken` away.
    let ours = |k: &str| k == LOST || k.starts_with(GONE);
    let mut mine = now.taken.clone();
    for (answer, keys) in &now.put {
        let keys = keys.iter().filter(|k| ours(k)).cloned();
        mine.entry(answer.clone()).or_default().extend(keys);
    }
    l.put = theirs.put;
    for (answer, keys) in &mut l.put {
        keys.retain(|k| !ours(k) || mine.get(answer).is_some_and(|s| s.contains(k)));
    }
    for (answer, keys) in &mut mine {
        keys.retain(|k| !l.put.get(answer).is_some_and(|s| s.contains(k)));
    }
    l.taken = mine;
    set_ledger(restored, &l);
}

/// Adds a draft's older notes, and its lists when it has no record of their files.
fn note_older(into: &mut Ledger, a: &Answers, of: &Ledger) {
    for (answer, kind, _) in LISTS {
        let mut rows = of.older.get(answer).cloned().unwrap_or_default();
        if !has_records(of, kind) && from_reader(a, answer, kind) {
            rows.extend_from_slice(list(a, answer));
        }
        add_rows(&mut into.older, answer, &rows);
    }
}

fn notes<'a>(l: &'a Ledger, answer: &str) -> &'a [Value] {
    l.gone.get(answer).map_or(&[], Vec::as_slice)
}

fn add_rows(into: &mut BTreeMap<String, Vec<Value>>, answer: &str, rows: &[Value]) {
    for row in rows {
        let kept = into.entry(answer.to_string()).or_default();
        if !kept.iter().any(|x| row_key(x) == row_key(row)) {
            kept.push(row.clone());
        }
    }
}

/// A version `main` kept can name rows that neither draft of a `restore` has.
pub fn keep_unrecorded(restored: &mut Answers, kept: &[Answers]) {
    let mut l = ledger(restored);
    for version in kept {
        note_older(&mut l, version, &ledger(version));
    }
    set_ledger(restored, &l);
}

/// The draft is damaged or gone: `base` gets what every version that can be read knows about
/// the files. The versions are walked from old to new, as the writes happened. A read after
/// the newest one is in none of them, so both lists are not read until a `put`.
pub fn recover(base: &mut Answers, kept: &[Answers]) {
    let mut all = Ledger::default();
    let mut before = &Answers::new();
    for version in kept.iter().rev() {
        let l = ledger(version);
        note_older(&mut all, version, &l);
        note_rows(&mut all, before, version);
        // The version's own notes, without what its `put` answered.
        for (answer, ..) in LISTS {
            add_rows(&mut all.gone, answer, notes(&l, answer));
            if let (Some(notes), Some(put)) = (all.gone.get_mut(answer), l.put.get(answer)) {
                notes.retain(|r| !put.contains(&gone_key(r)));
            }
        }
        for f in l.read {
            all.read.retain(|x| x.kind != f.kind || x.path != f.path);
            all.read.push(f);
        }
        before = version;
    }
    // Every saved row of the newest one counts: a removal can be newer than every version.
    for (answer, ..) in LISTS {
        add_rows(&mut all.gone, answer, list(before, answer));
    }
    all.gone.retain(|_, notes| !notes.is_empty());
    all.lost = LISTS.iter().map(|x| x.0.to_string()).collect();
    sort_files(&mut all);
    set_ledger(base, &all);
}

/// In a list's answered set: one removed row.
const GONE: &str = "gone ";

fn gone_key(entry: &Value) -> String {
    format!("{GONE}{}", row_key(entry))
}

/// Does this new row stand for an old one that is not in the list as it was? It keeps every
/// part of the old row's place, and it has all its days, or the same start and an end where
/// the old row had none. With a day that cannot be read: the same start or the same end.
fn stands_for(new: &Value, old: &Value) -> bool {
    let get = |v: &Value, k| norm(sfield(v, k).unwrap_or(""));
    let keeps = |k| get(old, k).is_empty() || get(old, k) == get(new, k);
    let study = |v| get(v, "what").starts_with("study");
    let place = match old.get("what") {
        None => keeps("address") && keeps("city") && keeps("country"),
        Some(_) => {
            new.get("what").is_some()
                && study(old) == study(new)
                && keeps("organization")
                && (!get(old, "organization").is_empty() || get(old, "what") == get(new, "what"))
        }
    };
    // `present`, or no `to` at all, is no end.
    let open = |v| matches!(get(v, "to").as_str(), "" | "present");
    let day = |v, k| get(v, k).parse::<NaiveDate>().ok();
    let end = |v| {
        if open(v) {
            Some(NaiveDate::MAX)
        } else {
            day(v, "to")
        }
    };
    let span = |v| day(v, "from").zip(end(v));
    let days = match span(old) {
        Some((from, to)) => span(new)
            .is_some_and(|(a, b)| a <= from && b >= to || a == from && open(old) && !open(new)),
        None => get(old, "from") == get(new, "from") || get(old, "to") == get(new, "to"),
    };
    place && days
}

/// The rows of a list in `next` that `before` does not have.
fn new_rows<'a>(before: &Answers, next: &'a Answers, answer: &str) -> Vec<&'a Value> {
    let had: BTreeSet<String> = list(before, answer).iter().map(row_key).collect();
    let rows = list(next, answer).iter();
    rows.filter(|r| !had.contains(&row_key(r))).collect()
}

/// A file still gives this row, and the list has it written another way: it is not lost.
fn merged(l: &Ledger, answer: &str, old: &Value, next: &Answers) -> bool {
    let (key, mut rows) = (row_key(old), l.read.iter().flat_map(|f| &f.rows));
    list(next, answer).iter().any(|n| twins(n, old)) && rows.any(|r| row_key(&r.entry) == key)
}

/// One write of the lists. A note clears when a new row stands for it, and each row that
/// `next` lost, with no such row, is noted.
fn note_rows(l: &mut Ledger, before: &Answers, next: &Answers) {
    for (answer, ..) in LISTS {
        let new = new_rows(before, next, answer);
        let open = |r: &Value| !new.iter().any(|n| stands_for(n, r));
        if let Some(notes) = l.gone.get_mut(answer) {
            notes.retain(open);
        }
        for row in new_rows(next, before, answer)
            .into_iter()
            .filter(|r| open(r))
        {
            if merged(l, answer, row, next) {
                continue;
            }
            add_rows(&mut l.gone, answer, std::slice::from_ref(row));
            // Gone again after a `put`: no `put`, also one taken back, answers this time.
            for set in [&mut l.put, &mut l.taken] {
                if let Some(answered) = set.get_mut(answer) {
                    answered.remove(&gone_key(row));
                }
            }
        }
    }
    l.gone.retain(|_, notes| !notes.is_empty());
}

/// Notes each saved row that `next` no longer has, so that it stays named: a file written
/// again without a row would else leave without a trace.
pub fn note_gone(before: &Answers, next: &mut Answers) {
    let mut l = ledger(next);
    let was = json!(l);
    note_rows(&mut l, before, next);
    if json!(l) != was {
        set_ledger(next, &l);
    }
}

/// The days of a row: all that a message says about it.
fn days(entry: &Value) -> String {
    let day = |k| sfield(entry, k).unwrap_or("");
    format!("{} to {}", day("from"), day("to"))
}

/// The days of each lease or LinkedIn row that `next` no longer has as it was: (rows whose
/// home, job or school is still there for some of the days, and rows that are not).
pub fn removed(before: &Answers, next: &Answers) -> (Vec<String>, Vec<String>) {
    let (mut changed, mut gone) = (vec![], vec![]);
    let l = ledger(next);
    for (answer, ..) in LISTS {
        let new = new_rows(before, next, answer);
        for e in new_rows(next, before, answer) {
            if merged(&l, answer, e, next) {
                continue;
            }
            let stands = new.iter().any(|n| stands_for(n, e));
            let into = if stands { &mut changed } else { &mut gone };
            into.push(days(e));
        }
    }
    (changed, gone)
}

/// A `restore` can bring back a row that no file gives now. The next `collect` of that kind
/// would remove it, so each view names it until then: (the answer, what to say).
pub fn unfiled(a: &Answers) -> Vec<(&'static str, String)> {
    let l = ledger(a);
    let mut out = vec![];
    for (answer, kind, _) in LISTS {
        if !from_reader(a, answer, kind) || !has_records(&l, kind) {
            continue;
        }
        let mut given: BTreeSet<String> = l
            .read
            .iter()
            .filter(|f| f.kind == kind)
            .flat_map(|f| f.rows.iter().map(|r| row_key(&r.entry)))
            .collect();
        // The older-version block names these rows.
        let answered = l.put.get(answer);
        given.extend(
            l.older
                .get(answer)
                .into_iter()
                .flatten()
                .filter(|e| !answered.is_some_and(|s| s.contains(&older_key(e))))
                .map(row_key),
        );
        let only: Vec<String> = list(a, answer)
            .iter()
            .filter(|e| !given.contains(&row_key(e)))
            .map(|e| format!("{} is in your list and in no file read since", days(e)))
            .collect();
        if !only.is_empty() {
            out.push((
                answer,
                format!(
                    "{}; the next `collect {kind}` that reads a row removes it: add the row back to its file and `collect {kind}` that same file (same name and folder) again, or check the whole list and `put` {answer} to keep it",
                    only.join("; ")
                ),
            ));
        }
    }
    out
}

/// Why each list is not ready: (the answer, what to say).
pub fn row_fails(a: &Answers) -> Vec<(&'static str, String)> {
    let l = ledger(a);
    let mut out = vec![];
    for (answer, kind, what) in LISTS {
        let saved = list(a, answer);
        let answered = l.put.get(answer);
        let done = |k: &String| answered.is_some_and(|s| s.contains(k));
        let mut open: Vec<String> = vec![];
        for f in l.read.iter().filter(|f| f.kind == kind) {
            let name = base_name(&f.path);
            open.extend(
                f.unread
                    .iter()
                    .filter(|u| !done(&open_key(&f.path, &u.id)))
                    .map(|u| u.note.clone()),
            );
            open.extend(
                f.rows
                    .iter()
                    .filter(|r| !done(&row_key(&r.entry)) && !in_list(saved, &r.entry))
                    .map(|r| {
                        format!(
                            "{name} row {} ({}, not in your list)",
                            r.row,
                            days(&r.entry)
                        )
                    }),
            );
        }
        // Two bad files at one path can give one note.
        let mut seen = BTreeSet::new();
        open.retain(|x| seen.insert(x.clone()));
        let mut apart = disagreements(&l, saved, answer, kind);
        apart.extend(cell_disagreements(&l, answer, kind));
        if !apart.is_empty() {
            out.push((
                answer,
                format!(
                    "two {kind} files do not agree about {what}, and paperbeaver does not choose: {}; make the files agree and `collect {kind}` the changed file again (for a newer export, copy the newer file over the old one, then collect it), or check the whole list and `put` {answer}",
                    apart.join("; ")
                ),
            ));
        }
        let gone: Vec<String> = l
            .gone
            .get(answer)
            .into_iter()
            .flatten()
            .filter(|r| !done(&gone_key(r)) && !saved.iter().any(|s| row_key(s) == row_key(r)))
            .map(days)
            .collect();
        if !gone.is_empty() {
            out.push((
                answer,
                format!(
                    "these rows are not in your list any more: {}; add them back to their file and `collect {kind}` that same file (same name and folder) again, or check the whole list and `put` {answer}",
                    gone.join("; ")
                ),
            ));
        }
        if l.lost.contains(answer) && !done(&LOST.to_string()) {
            let names: BTreeSet<&str> = l
                .read
                .iter()
                .filter(|f| f.kind == kind && !(f.rows.is_empty() && f.unread.is_empty()))
                .map(|f| base_name(&f.path))
                .collect();
            let known = match names.into_iter().collect::<Vec<_>>().join(", ") {
                n if n.is_empty() => n,
                n => format!(" (known: {n})"),
            };
            out.push((
                answer,
                format!(
                    "the record of your {kind} files is damaged or was lost, so a row that was not read could be gone without a word: `collect {kind}` with every file again{known}, then check your {answer} list against them and `put` {answer}"
                ),
            ));
        }
        if !open.is_empty() {
            out.push((
                answer,
                format!(
                    "{kind} rows not read or not saved, so {what} may be missing: {}; fix a row that is not read in its file and `collect {kind}` that same file (same name and folder) again, or check the whole list and `put` {answer} (only `put` closes a row that is not in your list, and the old rows of a renamed or moved file)",
                    open.join("; ")
                ),
            ));
        }
        let older: Vec<&Value> = l
            .older
            .get(answer)
            .into_iter()
            .flatten()
            .filter(|e| !done(&older_key(e)))
            .collect();
        out.extend(unfiled(a).into_iter().filter(|u| u.0 == answer));
        if !older.is_empty() || (from_reader(a, answer, kind) && !has_records(&l, kind)) {
            let read: Vec<Value> = l
                .read
                .iter()
                .filter(|f| f.kind == kind)
                .flat_map(|f| f.rows.iter().map(|r| r.entry.clone()))
                .collect();
            let gone: Vec<String> = older
                .into_iter()
                .filter(|e| !in_list(&read, e))
                .map(days)
                .collect();
            let gone = if gone.is_empty() {
                String::new()
            } else {
                format!(
                    " (saved before and in no file read since: {})",
                    gone.join(", ")
                )
            };
            out.push((
                answer,
                format!(
                    "an older version read your {answer} and could skip rows, so they are not read in full{gone}: check every row and `put` {answer}"
                ),
            ));
        }
    }
    out
}

// ---- LinkedIn data export ----

fn place(loc: &str, o: &mut Map<String, Value>) {
    let parts: Vec<&str> = loc
        .split(',')
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .collect();
    if parts.is_empty() {
        return;
    }
    if parts.len() == 1 && (canada(Some(parts[0])) || ICAO.iter().any(|(_, n)| *n == parts[0])) {
        o.insert("country".into(), json!(parts[0]));
        return;
    }
    let city = Regex::new(r"(?i)\s+(Area|Metropolitan Area|Region)$")
        .unwrap()
        .replace(parts[0], "");
    o.insert("city".into(), json!(city));
    if parts.len() > 1 {
        o.insert("country".into(), json!(parts[parts.len() - 1]));
    }
}

/// The rows of one LinkedIn file that holds jobs or schools, or of a file with a name that is
/// not known. None: a contact file, which holds no rows.
pub fn linkedin_rows(file: &str, text: &str) -> Option<(Vec<Saved>, Vec<Unread>)> {
    let is = |re: &str| Regex::new(&format!("(?i){re}")).unwrap().is_match(file);
    let mut unread = vec![];
    let mut out = vec![];
    for (table, spec) in [("positions", &POSITIONS), ("education", &EDUCATION)] {
        if !is(table) {
            continue;
        }
        for (row, r, from, to) in rows_of(file, text, spec, &mut unread) {
            let mut o = Map::new();
            o.insert("from".into(), json!(from));
            o.insert("to".into(), json!(to));
            let filled = |k| cell(&r, k).filter(|v| !v.is_empty());
            if table == "positions" {
                o.insert("what".into(), json!(filled("Title").unwrap_or("work")));
                if let Some(c) = cell(&r, "Company Name") {
                    o.insert("organization".into(), json!(c));
                }
                place(cell(&r, "Location").unwrap_or(""), &mut o);
            } else {
                let what = filled("Degree Name").map_or("study".into(), |d| format!("study: {d}"));
                o.insert("what".into(), json!(what));
                if let Some(s) = cell(&r, "School Name") {
                    o.insert("organization".into(), json!(s));
                }
            }
            let entry = Value::Object(o);
            let other = BTreeMap::new();
            out.push(Saved { row, entry, other });
        }
    }
    if is("positions|education") {
        return Some((out, unread));
    }
    if is("email|phone") {
        return None;
    }
    // A file with another name is not read at all.
    let note = format!(
        "{file} (not a file it knows by name: Positions.csv, Education.csv, Email Addresses.csv or PhoneNumbers.csv)"
    );
    Some((out, vec![whole_file(note, text.as_bytes())]))
}

/// LinkedIn "Get a copy of your data": the email and phone of Email Addresses and PhoneNumbers.
pub fn parse_linkedin_contact(files: &[(String, String)]) -> Partial {
    let get = |re: &str| {
        let re = Regex::new(&format!("(?i){re}")).unwrap();
        files
            .iter()
            .find(|(n, _)| re.is_match(n))
            .map(|(_, t)| csv(t))
            .unwrap_or_default()
    };
    let mut out = Partial::new();
    let yes = Regex::new("(?i)yes").unwrap();
    let mobile = Regex::new("(?i)mobile").unwrap();
    let emails = get("email");
    let email = emails
        .iter()
        .find(|r| yes.is_match(cell(r, "Primary").unwrap_or("")))
        .or(emails.first())
        .and_then(|r| cell(r, "Email Address"))
        .filter(|e| !e.is_empty());
    let phones = get("phone");
    let phone = phones
        .iter()
        .find(|r| mobile.is_match(cell(r, "Type").unwrap_or("")))
        .or(phones.first())
        .and_then(|r| cell(r, "Number"))
        .filter(|p| !p.is_empty());
    if email.is_some() || phone.is_some() {
        let mut c = Map::new();
        if let Some(e) = email {
            c.insert("email".into(), json!(e));
        }
        if let Some(p) = phone {
            c.insert("phone".into(), json!(p));
        }
        out.insert("contact".into(), Value::Object(c));
    }
    out
}

// ---- Machine readable zone (passport TD3, PR card TD1) ----

fn val(c: u8) -> u32 {
    match c {
        b'<' => 0,
        b'0'..=b'9' => u32::from(c - b'0'),
        _ => u32::from(c) - 55, // A=10
    }
}
/// ICAO 9303 check digit (weights 7, 3, 1).
pub fn check(s: &str) -> u32 {
    s.bytes()
        .enumerate()
        .map(|(i, c)| val(c) * [7, 3, 1][i % 3])
        .sum::<u32>()
        % 10
}
fn ok(field: &str, digit: u8) -> bool {
    (digit as char).to_digit(10) == Some(check(field))
}
/// YYMMDD to a day: a birth year in the future is last century; an expiry is this century.
fn yymmdd(s: &str, birth: bool, today: &str) -> Option<String> {
    let mut y = 2000 + s[..2].parse::<i32>().ok()?;
    if birth && format!("{y}{}", &s[2..]) > today.replace('-', "") {
        y -= 100;
    }
    day(&format!("{y}-{}-{}", &s[2..4], &s[4..6]), false).filter(|d| is_day(d))
}
fn names(s: &str) -> (String, String) {
    let (fam, giv) = s.split_once("<<").unwrap_or((s, ""));
    let re = Regex::new("<+").unwrap();
    let clean = |x: &str| re.replace_all(x, " ").trim().to_string();
    (clean(fam), clean(giv))
}

#[derive(Debug, Clone, PartialEq)]
pub struct Mrz {
    pub passport: bool,
    pub country: String,
    pub nationality: String,
    pub number: String,
    pub family: String,
    pub given: String,
    pub birth: Option<String>,
    pub expires: Option<String>,
    /// Every check digit right: a misread letter fails here.
    pub valid: bool,
}

/// Parses a TD3 (passport, 2 lines of 44) or TD1 (card, 3 lines of 30) zone.
pub fn parse_mrz(text: &str, today: &str) -> Option<Mrz> {
    let shape = Regex::new("^[A-Z0-9<]{30,44}$").unwrap();
    let lines: Vec<String> = text
        .to_uppercase()
        .lines()
        .map(|l| {
            l.chars()
                .filter(|c| !c.is_whitespace())
                .map(|c| if c == '«' { '<' } else { c })
                .collect::<String>()
        })
        .filter(|l| shape.is_match(l))
        .collect();
    let nolt = |s: &str| s.replace('<', "");
    if let Some(i) = (0..lines.len())
        .find(|&i| lines[i].len() == 44 && lines.get(i + 1).is_some_and(|l| l.len() == 44))
    {
        let (l1, l2) = (&lines[i], &lines[i + 1]);
        let b = l2.as_bytes();
        let (family, given) = names(&l1[5..]);
        let valid = ok(&l2[0..9], b[9])
            && ok(&l2[13..19], b[19])
            && ok(&l2[21..27], b[27])
            && ok(
                &format!("{}{}{}", &l2[0..10], &l2[13..20], &l2[21..43]),
                b[43],
            );
        return Some(Mrz {
            passport: true,
            country: nolt(&l1[2..5]),
            nationality: nolt(&l2[10..13]),
            number: nolt(&l2[0..9]),
            family,
            given,
            birth: yymmdd(&l2[13..19], true, today),
            expires: yymmdd(&l2[21..27], false, today),
            valid,
        });
    }
    let i = (0..lines.len()).find(|&k| {
        lines[k].len() == 30
            && lines.get(k + 1).is_some_and(|l| l.len() == 30)
            && lines.get(k + 2).is_some_and(|l| l.len() == 30)
    })?;
    let (l1, l2, l3) = (&lines[i], &lines[i + 1], &lines[i + 2]);
    let (b1, b2) = (l1.as_bytes(), l2.as_bytes());
    let valid = ok(&l1[5..14], b1[14])
        && ok(&l2[0..6], b2[6])
        && ok(&l2[8..14], b2[14])
        && ok(
            &format!("{}{}{}{}", &l1[5..30], &l2[0..7], &l2[8..15], &l2[18..29]),
            b2[29],
        );
    let (family, given) = names(l3);
    Some(Mrz {
        passport: false,
        country: nolt(&l1[2..5]),
        nationality: nolt(&l2[15..18]),
        number: nolt(&l1[5..14]),
        family,
        given,
        birth: yymmdd(&l2[0..6], true, today),
        expires: yymmdd(&l2[8..14], false, today),
        valid,
    })
}

/// ICAO country codes to the names the IRCC form lists (common ones; others stay codes).
pub const ICAO: &[(&str, &str)] = &[
    ("CAN", "Canada"),
    ("USA", "United States"),
    ("GBR", "United Kingdom"),
    ("RUS", "Russia"),
    ("UKR", "Ukraine"),
    ("BLR", "Belarus"),
    ("KAZ", "Kazakhstan"),
    ("IND", "India"),
    ("CHN", "China"),
    ("MEX", "Mexico"),
    ("BRA", "Brazil"),
    ("FRA", "France"),
    ("DEU", "Germany"),
    ("D", "Germany"),
    ("ESP", "Spain"),
    ("ITA", "Italy"),
    ("PRT", "Portugal"),
    ("NLD", "Netherlands"),
    ("POL", "Poland"),
    ("TUR", "Turkey"),
    ("GEO", "Georgia"),
    ("ARM", "Armenia"),
    ("SRB", "Serbia"),
    ("THA", "Thailand"),
    ("IDN", "Indonesia"),
    ("VNM", "Vietnam"),
    ("PHL", "Philippines"),
    ("ISR", "Israel"),
    ("ARE", "United Arab Emirates"),
    ("AUS", "Australia"),
    ("JPN", "Japan"),
    ("KOR", "South Korea"),
    ("ARG", "Argentina"),
    ("COL", "Colombia"),
    ("UTO", "Utopia"), // ICAO's own specimen country
];
fn country(code: &str) -> String {
    ICAO.iter()
        .find(|(c, _)| *c == code)
        .map_or(code.to_string(), |(_, n)| n.to_string())
}

/// An English month (or its first 3 letters) or a French one, as cards shorten it.
fn card_month(m: &str) -> Option<u32> {
    let m = m.to_uppercase().replace('É', "E").replace('Û', "U");
    match m.as_str() {
        "JANV" | "JANVIER" => Some(1),
        "FEV" | "FEVR" | "FEVRIER" => Some(2),
        "AVR" | "AVRIL" => Some(4),
        "MAI" => Some(5),
        "JUIN" => Some(6),
        "JUIL" | "JUILLET" => Some(7),
        "AOUT" => Some(8),
        // "JUI" alone is June or July: no match, never a guess.
        _ => [
            "JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC",
        ]
        .iter()
        .position(|e| m.starts_with(e))
        .map(|i| i as u32 + 1),
    }
}

/// A day the way the card prints it: "01 JUN / JUIN 21" (month in two languages or French
/// only, a 2-digit year). A 2-digit year after today's is read as the last century.
fn card_day(s: &str, today: &str) -> Option<String> {
    let c = Regex::new(r"^(\d{1,2}) (\p{L}{3,})(?: ?/ ?\p{L}+)? (\d{4}|\d{2})$")
        .unwrap()
        .captures(s.trim())?;
    let mut year: i32 = c[3].parse().ok()?;
    if c[3].len() == 2 {
        let now: i32 = today.get(..4)?.parse().ok()?;
        year += now / 100 * 100;
        if year > now {
            year -= 100;
        }
    }
    NaiveDate::from_ymd_opt(year, card_month(&c[2])?, c[1].parse().ok()?).map(iso)
}

/// The PR card: the back's TD1 zone (name, birth); the front's "PR since" and UCI, which
/// Claude transcribes from the owner's photo. Also returns whether the zone's digits hold.
pub fn parse_pr_card(text: &str, today: &str) -> (Partial, Option<bool>) {
    let mut out = Partial::new();
    let uci = Regex::new(r"(?i)\b(?:UCI|IUC|client)[^\d\n]{0,20}(\d[\d -]{6,12}\d)\b").unwrap();
    if let Some(c) = uci.captures(text) {
        out.insert("uci".into(), json!(c[1].replace([' ', '-'], "")));
    }
    let since = Regex::new(
        r"(?i)(?:PR since|RP depuis|permanent resident since|date of landing)[^\d]{0,20}(\d{4}[-/ ]\d{2}[-/ ]\d{2}|\d{1,2} \p{L}{3,9}(?: ?/ ?\p{L}{3,9})? (?:\d{4}|\d{2})\b|[A-Za-z]{3,9} \d{1,2},? \d{4})",
    )
    .unwrap();
    if let Some(c) = since.captures(text) {
        let s = c[1].replace('/', "-");
        let s = Regex::new(r"(\d{4}) (\d{2}) (\d{2})")
            .unwrap()
            .replace(&s, "$1-$2-$3");
        if let Some(d) = card_day(&c[1], today).or_else(|| day(&s, false)) {
            out.insert("pr_date".into(), json!(d));
        }
    }
    let mut valid = None;
    if let Some(m) = parse_mrz(text, today) {
        valid = Some(m.valid);
        if m.valid {
            out.insert("name".into(), json!({"family": m.family, "given": m.given}));
            if let Some(b) = m.birth {
                out.insert("birth_date".into(), json!(b));
            }
        }
    }
    (out, valid)
}

/// A passport's data page zone: one row of `passports`, and the citizenship it shows.
pub fn parse_passport(text: &str, today: &str) -> (Partial, Option<bool>) {
    let mut out = Partial::new();
    let Some(m) = parse_mrz(text, today).filter(|m| m.passport) else {
        return (out, None);
    };
    if !m.valid {
        return (out, Some(false));
    }
    let issued = Regex::new(
        r"(?i)(?:date of issue|issued|d[ée]livrance)[^\d]{0,20}(\d{4}-\d{2}-\d{2}|\d{1,2} [A-Za-z]{3,9} \d{4}|\d{1,2}\.\d{1,2}\.\d{4})",
    )
    .unwrap()
    .captures(text)
    .and_then(|c| {
        // Many passports print the day first, with dots: 16.04.2018.
        NaiveDate::parse_from_str(&c[1], "%d.%m.%Y")
            .ok()
            .map(iso)
            .or_else(|| day(&c[1], false))
    });
    let mut p = Map::new();
    p.insert(
        "holder".into(),
        json!({"family": m.family, "given": m.given}),
    );
    p.insert("number".into(), json!(m.number));
    p.insert("country".into(), json!(country(&m.country)));
    if let Some(i) = issued {
        p.insert("issued".into(), json!(i));
    }
    if let Some(e) = m.expires {
        p.insert("expires".into(), json!(e));
    }
    out.insert("passports".into(), json!([p]));
    if !m.nationality.is_empty() && m.nationality != "CAN" {
        out.insert(
            "other_status".into(),
            json!([{"country": country(&m.nationality), "status": "citizen"}]),
        );
    }
    (out, Some(true))
}

fn first_kind(text: &str, kinds: &[(&str, &str)]) -> Option<String> {
    let t = text.to_lowercase();
    kinds
        .iter()
        .find(|(re, _)| Regex::new(re).unwrap().is_match(&t))
        .map(|(_, k)| k.to_string())
}

/// A second ID (driver's licence, health card, provincial photo card): the two IDs to copy.
pub fn parse_id(text: &str) -> Partial {
    let k = first_kind(
        text,
        &[
            (
                r"driver'?s? licen[cs]e|permis de conduire|licence class",
                "drivers-licence",
            ),
            (r"health card|ohip|carte sant", "health-card"),
            (r"photo card|identification card", "provincial-photo-id"),
        ],
    );
    k.map(|k| Partial::from_iter([("ids".to_string(), json!(["pr-card", k]))]))
        .unwrap_or_default()
}

/// A test result or diploma: which proof it is.
pub fn parse_language(text: &str) -> Partial {
    let k = first_kind(
        text,
        &[
            (r"celpip[- ]?ls", "celpip-ls"),
            (r"celpip", "celpip"),
            (r"ielts", "ielts"),
            (r"pte core|pte-core", "pte-core"),
            (r"\btef\b", "tef"),
            (r"\btcf\b", "tcf"),
            (r"\blinc\b", "linc"),
            (r"\bclic\b", "clic"),
            (r"transcript", "transcript"),
            (r"diploma|degree", "diploma"),
        ],
    );
    k.map(|k| Partial::from_iter([("language_proof".to_string(), json!(k))]))
        .unwrap_or_default()
}

/// A year in the line that is not part of a date (2024-04-15).
fn bare_year(line: &str) -> Option<i64> {
    let b = line.as_bytes();
    Regex::new(r"20\d{2}")
        .unwrap()
        .find_iter(line)
        .find_map(|m| {
            let edge = |c: Option<&u8>| c.is_some_and(|c| c.is_ascii_digit() || *c == b'-');
            let before = m.start().checked_sub(1).and_then(|i| b.get(i));
            (!edge(before) && !edge(b.get(m.end()))).then(|| m.as_str().parse().ok())?
        })
}

/// CRA My Account "Tax returns": which years were filed (assessed, reassessed, filed,
/// received or processed). A year marked not filed is not filed.
pub fn parse_cra(text: &str) -> Partial {
    let tax_year = Regex::new(r"(?i)tax year\D{0,3}(20\d{2})").unwrap();
    let filed_re = Regex::new(r"(?i)assessed|filed|received|processed|reassessed").unwrap();
    let not_re = Regex::new(r"(?i)not filed|no return").unwrap();
    let not_any = Regex::new(r"(?i)not filed|no return|not on file").unwrap();
    let mut years = BTreeMap::<i64, bool>::new();
    for line in text.lines() {
        let y = tax_year
            .captures(line)
            .and_then(|c| c[1].parse().ok())
            .or_else(|| bare_year(line));
        let Some(y) = y else { continue };
        let filed = filed_re.is_match(line) && !not_re.is_match(line);
        if not_any.is_match(line) || filed {
            let e = years.entry(y).or_insert(false);
            *e = *e || filed;
        }
    }
    let sin = Regex::new(r"(?i)social insurance number[^\d]{0,10}(\d{3}[\s-]?\d{3}[\s-]?\d{3})\b")
        .unwrap()
        .captures(text)
        .map(|c| {
            c[1].chars()
                .filter(char::is_ascii_digit)
                .collect::<String>()
        });
    if years.is_empty() && sin.is_none() {
        return Partial::new();
    }
    let mut t = Map::new();
    if let Some(s) = sin {
        t.insert("sin".into(), json!(s));
    }
    t.insert(
        "years".into(),
        years
            .iter()
            .map(|(y, f)| json!({"year": y, "required": f, "filed": f}))
            .collect(),
    );
    Partial::from_iter([("taxes".to_string(), Value::Object(t))])
}

/// Leases, bills and moving mail: one row per home (from, to, address, city, country,
/// postal_code) as CSV. `from` and `to` are whole days; `to` may be "present".
pub fn lease_rows(file: &str, text: &str) -> (Vec<Saved>, Vec<Unread>) {
    let mut unread = vec![];
    let mut out = vec![];
    for (row, r, from, to) in rows_of(file, text, &LEASES, &mut unread) {
        let f = |a: &str, b: &str| cell(&r, a).or_else(|| cell(&r, b));
        let mut o = Map::new();
        o.insert("from".into(), json!(from));
        o.insert("to".into(), json!(to));
        for (k, a, b) in [
            ("address", "address", "Address"),
            ("city", "city", "City"),
            ("country", "country", "Country"),
        ] {
            if let Some(v) = f(a, b) {
                o.insert(k.into(), json!(v));
            }
        }
        let province = f("province", "Province").filter(|p| !p.is_empty());
        for (k, v) in [
            ("postal_code", f("postal_code", "Postal")),
            ("province", province.or_else(|| f("state", "State"))),
        ] {
            if let Some(v) = v.filter(|v| !v.is_empty()) {
                o.insert(k.into(), json!(v));
            }
        }
        let entry = Value::Object(o);
        // A second column with a read name says the same, or the row was named above.
        let needed = [LEASES.start, LEASES.end]
            .into_iter()
            .chain(LEASES.more.to_vec());
        let read: Vec<&str> = needed
            .chain(LEASES.also.iter().map(|a| a.0))
            .flatten()
            .copied()
            .collect();
        let mut other: BTreeMap<String, (String, String)> = BTreeMap::new();
        for (h, v) in &r {
            if !read.contains(&h.as_str()) && !norm(v).is_empty() {
                let cell = other.entry(flat(h)).or_insert((h.clone(), String::new()));
                cell.1 += &fingerprint(norm(v).as_bytes());
            }
        }
        out.push(Saved { row, entry, other });
    }
    (out, unread)
}

/// A separation agreement, a divorce or marriage certificate: the status today.
pub fn parse_marital(text: &str) -> Partial {
    let k = first_kind(
        text,
        &[
            (
                r"certificate of divorce|divorce order|judgment of divorce",
                "divorced",
            ),
            (
                r"separation agreement|separated on|date of separation",
                "separated",
            ),
            (r"common[- ]law", "common-law"),
            (r"marriage certificate|certificate of marriage", "married"),
        ],
    );
    k.map(|k| Partial::from_iter([("marital_status".to_string(), json!(k))]))
        .unwrap_or_default()
}

// ---- Derived answers ----

/// Answers that follow from the others: the contact address from the current home, the
/// city, other names, the sign day, police certificates, stays before PR, tax years.
pub fn derive(a: &Answers, stays: &[Stay], today: &str, vault_key: &[u8; 32]) -> Partial {
    let mut out = Partial::new();
    let cur = list(a, "addresses")
        .iter()
        .find(|x| sfield(x, "to") == Some("present") && canada(sfield(x, "country")));
    if let Some(cur) = cur {
        // Merge keeps a contact the owner wrote and fills only its missing fields.
        if let Some(addr) = sfield(cur, "address").filter(|s| !s.is_empty()) {
            let mut c = Map::new();
            c.insert("address".into(), json!(addr));
            if let Some(p) = cur.get("postal_code") {
                c.insert("postal_code".into(), p.clone());
            }
            out.insert("contact".into(), Value::Object(c));
        }
        if let Some(city) = sfield(cur, "city").filter(|s| !s.is_empty()) {
            out.insert("city".into(), json!(city));
        }
    }
    // A passport in another name means another name; all in the PR card's name means none.
    let key = |n: Option<&Value>| {
        let f = |k| n.and_then(|n| sfield(n, k)).unwrap_or("").to_string();
        format!("{}|{}", f("family"), f("given"))
            .to_uppercase()
            .chars()
            .filter(|c| c.is_ascii_uppercase() || *c == '|')
            .collect::<String>()
    };
    let holders: Vec<&Value> = list(a, "passports")
        .iter()
        .filter_map(|p| p.get("holder"))
        .filter(|h| truthy(h.get("family")))
        .collect();
    if let Some(name) = get(a, "name")
        && !holders.is_empty()
    {
        let others: Vec<Value> = holders
            .iter()
            .filter(|h| key(Some(h)) != key(Some(name)))
            .map(|h| {
                let mut o = Map::new();
                for k in ["family", "given"] {
                    if let Some(v) = h.get(k) {
                        o.insert(k.into(), v.clone());
                    }
                }
                Value::Object(o)
            })
            .collect();
        // Another name may be a change since PR: then the owner answers.
        out.insert(
            "name_changed_since_pr".into(),
            if others.is_empty() {
                json!(false)
            } else {
                Value::Null
            },
        );
        out.insert("other_names".into(), Value::Array(others));
    }
    // The sign day: the first day with enough days in Canada. Merge keeps one the owner wrote.
    let pr = vday(get(a, "pr_date"));
    // With no day to give, `Null` takes away the one worked out before; the owner's stays.
    let day = get(a, "trips").and_then(|_| count(a, today, today)?.earliest);
    out.insert("sign_date".into(), json!(day));
    // The owner's sign day: one they wrote, or a derived one they edited (its mark differs).
    let src = |m: &str| {
        a.get(m)
            .and_then(|s| s.get("sign_date"))
            .and_then(Value::as_str)
    };
    let sd = get(a, "sign_date");
    let derived = src("_sources") == Some("derived")
        && src("_marks").is_some_and(|m| marked(m, sd.unwrap_or(&Value::Null), vault_key));
    let mine = truthy(sd) && !derived;
    let sign = if mine {
        sd.cloned()
    } else {
        out.get("sign_date").cloned().or(sd.cloned())
    };
    if let Some(sign) = sign.filter(|s| truthy(Some(s)))
        && get(a, "trips").is_some()
        && get(a, "addresses").is_some()
    {
        let mut b = a.clone();
        b.insert("sign_date".into(), sign);
        // None needed: the list is []; needed: a derived [] goes, and the owner lists theirs.
        // It cannot tell: no list is written, so nothing reads as none needed.
        let police = police_countries(&b);
        let need = !police.need.is_empty() || police.unknown.is_some();
        out.insert(
            "police_certificates".into(),
            if need { Value::Null } else { json!([]) },
        );
    }
    if let Some(pr) = pr
        && !stays.is_empty()
        && get(a, "temp_periods").is_none()
    {
        out.insert(
            "temp_periods".into(),
            Value::Array(temp_from_stays(stays, pr)),
        );
    }
    // A tax year you worked in Canada had to be filed.
    if let (Some(Value::Object(t)), Some(_)) = (get(a, "taxes"), get(a, "activities"))
        && let Some(ys) = t.get("years").and_then(Value::as_array)
    {
        let years: Vec<Value> = ys
            .iter()
            .map(|y| {
                let yr = y.get("year").and_then(Value::as_i64).unwrap_or(0);
                let worked = list(a, "activities").iter().any(|x| {
                    let from = sfield(x, "from").unwrap_or("");
                    let to = sfield(x, "to").unwrap_or("");
                    canada(sfield(x, "country"))
                        && !sfield(x, "what").unwrap_or("").starts_with("study")
                        && from <= format!("{yr}-12-31").as_str()
                        && (to == "present" || to >= format!("{yr}-01-01").as_str())
                });
                let mut y = y.clone();
                if let Some(o) = y.as_object_mut()
                    && !truthy(o.get("required"))
                {
                    o.insert("required".into(), json!(worked));
                }
                y
            })
            .collect();
        let mut t = t.clone();
        t.insert("years".into(), Value::Array(years));
        out.insert("taxes".into(), Value::Object(t));
    }
    out
}

#[cfg(test)]
mod merged_row_tests {
    use super::*;

    /// A file still gives a row. It is no removal only when the list has the same home and days.
    #[test]
    fn a_row_a_file_gives_is_named_when_the_list_holds_only_another_home() {
        let home = |address: &str| {
            json!({"from": "2019-01-01", "to": "2020-06-30", "address": address,
                   "city": "Town", "country": "Freedonia"})
        };
        for (address, named) in [("12 Sample Street", 0), ("9 Other Road", 1)] {
            let file: FileRead = serde_json::from_value(json!({
                "path": "a.csv", "kind": "leases",
                "rows": [{"row": 1, "entry": home("12 Sample St")}],
            }))
            .unwrap();
            let mut before = Answers::new();
            record(&mut before, "leases", &[file]);
            before.insert("addresses".into(), json!([home("12 Sample St")]));
            let mut next = before.clone();
            next.insert("addresses".into(), json!([home(address)]));
            assert_eq!(removed(&before, &next).1.len(), named, "{address}");
            note_gone(&before, &mut next);
            assert_eq!(ledger(&next).gone.len(), named, "{address}");
        }
    }
}
