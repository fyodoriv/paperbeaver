//! The citizenship judge's verbs (ported from sidequest
//! `scripts/citizenship-judge.ts`):
//!   answers [file] [--json]        ready? exit 0 only when nothing to fix or answer
//!   questions [file] [--json]      the questions still missing (all, with no draft)
//!   screen <screen.json> [--answers file] [--json]   a typed form screen vs the answers
//!   template [--out file]          a blank TOML answers file (--out: mode 600)
//!   put <file.toml>                the owner's answers from a scratch file (then deleted)
//!   show [file] [--reveal]         the answers, ID numbers hidden (--reveal: owner check)
//!   collect <kind> <file...>       parse one source and merge it in
//!   collect-all <dir>              every source file in a folder
//!   status [--json]                each question: done, fix, open, confirm
//!   police                         countries that need a certificate
//!   versions | restore <name>
//!   proof <question> <image> --source "<where>" [--url u] [--note n]
//!   report                         the evidence page (mode 600), path printed (owner check)
//! The draft is `<user dir>/paperwork/citizenship/answers.sqv`, sealed. The judges never
//! print names, ID numbers or contact details: only dates, day counts and countries.
//! Errors (usage included) come back as `Err`, exit 2.

use super::answers::{
    Answers, OLDER_ROW, READER, answered_warnings, country_name, country_warning, day_fault,
    judge_answers, judge_screen, police_countries, presence_unknown, questions, shared_day_warning,
    uncovered_text,
};
use super::collect::{self as c, Partial};
use super::draft::{
    self, add_proof, answers_file, citizenship_dir, coverage, drop_stale, keep_version,
    list_versions, merge, open_scratch, read_answers, read_proof, sealed, status, upgrade_marks,
    versions_dir, write_answers,
};
use super::evidence::{EvidenceInput, evidence_page};
use super::safe::{check_part, masked};
use crate::paperwork::cli::{self, Owner};
use crate::paperwork::{presence, vault};
use chrono::NaiveDate;
use serde_json::Value;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// How `collect nomads` starts its refusal of a file with no readable stay.
const NO_STAYS: &str = "collect nomads: no stay could be read";
const NO_ROWS: &str = "no readable row";
pub const KINDS: &[&str] = &[
    "pr-card", "passport", "id", "marital", "language", "leases", "linkedin", "nomads", "cra",
];
/// The longest the evidence page may live.
const PAGE_SECS: u64 = 600;
/// A full path, so a fake `sh` first on PATH never gets the page. Windows has no /bin/sh.
const SHELL: &str = if cfg!(windows) { "sh" } else { "/bin/sh" };
const EVIDENCE_TTL_ENV: &str = "PAPERBEAVER_EVIDENCE_TTL_SECS";

struct Args {
    pos: Vec<String>,
    json: bool,
    reveal: bool,
    today: String,
    answers: Option<String>,
    source: Option<String>,
    url: Option<String>,
    note: Option<String>,
    out: Option<String>,
}

fn parse(args: &[String], today: NaiveDate) -> Result<Args, String> {
    let mut a = Args {
        pos: vec![],
        json: false,
        reveal: false,
        today: today.format("%Y-%m-%d").to_string(),
        answers: None,
        source: None,
        url: None,
        note: None,
        out: None,
    };
    let mut it = args.iter();
    while let Some(x) = it.next() {
        let mut val = || it.next().cloned().ok_or(format!("{x} needs a value"));
        match x.as_str() {
            "--json" => a.json = true,
            "--reveal" => a.reveal = true,
            "--today" => a.today = val()?,
            "--answers" => a.answers = Some(val()?),
            "--source" => a.source = Some(val()?),
            "--url" => a.url = Some(val()?),
            "--note" => a.note = Some(val()?),
            "--out" => a.out = Some(val()?),
            _ => a.pos.push(x.clone()),
        }
    }
    Ok(a)
}

fn ttl() -> u64 {
    std::env::var(EVIDENCE_TTL_ENV)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(PAGE_SECS)
        .min(PAGE_SECS)
}
fn mode_open(p: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(p).is_ok_and(|m| m.permissions().mode() & 0o077 != 0)
    }
    #[cfg(not(unix))]
    {
        let _ = p;
        false
    }
}
fn chmod600(p: &Path) -> Result<(), String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o600))
            .map_err(|e| format!("cannot protect {}: {e}", p.display()))?;
    }
    Ok(())
}
fn load_exists(file: &Path) -> Result<(), String> {
    if !file.exists() {
        return Err(format!(
            "no answers file at {}: run `template --out <file>`, fill it, then `put <file>`",
            file.display()
        ));
    }
    Ok(())
}
fn load(file: &Path) -> Result<(Answers, bool), String> {
    load_exists(file)?;
    Ok((read_answers(file)?, mode_open(file)))
}
/// A read error names the file only: folders stay private.
fn cannot_read(path: &str, e: std::io::Error) -> String {
    format!("cannot read {}: {e}", file_name(path))
}

fn read(p: &str) -> Result<String, String> {
    std::fs::read_to_string(p).map_err(|e| cannot_read(p, e))
}
fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// ID numbers leave the sealed draft only when macOS confirms the owner.
fn confirm_owner(what: &str) -> Result<(), String> {
    if presence::confirm(&format!(
        "show your ID numbers (paperbeaver citizenship {what})"
    )) {
        return Ok(());
    }
    Err(format!(
        "{what}: macOS did not confirm you (Touch ID or your login password), so nothing private was shown or written"
    ))
}

/// The evidence page lives at most its time to live: any command removes an older one.
/// A temp file that a stopped `report` left behind holds the same page, so it goes too.
pub fn remove_old_page(user_dir: &Path) {
    let dir = citizenship_dir(user_dir);
    remove_if_older(&dir.join("evidence.html"), ttl());
    remove_old_temps(&dir);
}

fn remove_old_temps(dir: &Path) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if name.starts_with("evidence.") && name.ends_with(".tmp") {
            // A minute, so a `report` that is writing right now keeps its file.
            remove_if_older(&e.path(), 60);
        }
    }
}

fn remove_if_older(file: &Path, secs: u64) {
    if let Ok(m) = std::fs::metadata(file)
        && m.modified()
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|e| e.as_secs() > secs)
    {
        let _ = std::fs::remove_file(file);
    }
}

/// Starts the detached timer that removes the page. When it cannot start, the page is
/// removed now: a plain page must never be left with nothing to remove it.
fn start_removal(shell: &str, secs: u64, page: &Path) -> Result<(), String> {
    let mut timer = std::process::Command::new(shell);
    // Its own process group: stopping this command must not stop the timer.
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut timer, 0);
    let started = timer
        .args(["-c", "sleep \"$1\"; rm -f \"$2\"", "sh", &secs.to_string()])
        .arg(page)
        // The timer needs `sleep` and `rm`, whatever the caller's PATH is.
        .env("PATH", "/usr/bin:/bin")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
    started.map(|_| ()).map_err(|_| {
        let _ = std::fs::remove_file(page);
        "report: the timer that removes the page could not start, so the page was removed".into()
    })
}

pub fn run(args: &[String], user_dir: &Path, today: NaiveDate) -> Result<(String, i32), String> {
    cli::at_terminal(|owner| run_as(args, user_dir, today, owner))
}

pub fn run_as(
    args: &[String],
    user_dir: &Path,
    today: NaiveDate,
    owner: &mut Owner,
) -> Result<(String, i32), String> {
    let a = parse(args, today)?;
    let today = a.today.as_str();
    let dir = citizenship_dir(user_dir);
    let mut out = String::new();
    remove_old_page(user_dir);
    let verb = a.pos.first().map_or("answers", String::as_str);
    let arg = a.pos.get(1).map(String::as_str);
    let default = answers_file(user_dir);
    let file_of = || a.answers.as_ref().map_or(default.clone(), PathBuf::from);
    // A verb that writes the draft writes it sealed: a plain --answers file is refused.
    let write_file = || -> Result<PathBuf, String> {
        let f = file_of();
        if sealed(&f) {
            if !f.exists() {
                recover(&f, today)?;
            }
            Ok(f)
        } else {
            Err(format!(
                "{verb}: --answers must name a sealed .sqv file; it never writes plain text"
            ))
        }
    };

    match verb {
        "answers" => {
            let file = arg.map_or(default.clone(), PathBuf::from);
            let (ans, open) = load(&file)?;
            let mut f = judge_answers(&ans, today);
            let fail = |id: &str, msg: String| super::answers::Finding { id: id.into(), level: "FAIL", msg };
            if open {
                f.insert(0, fail("file", format!("others can read {}: run chmod 600 on it", file.display())));
            }
            for p in open_scratch(&[std::env::temp_dir()]) {
                f.insert(
                    0,
                    fail(
                        "scratch",
                        format!(
                            "others can read {}: run `put` on it or delete it (make the next one with `template --out <file>`)",
                            p.display()
                        ),
                    ),
                );
            }
            let fails = f.iter().filter(|x| x.level == "FAIL").count();
            let asks = f.iter().filter(|x| x.level == "ASK").count();
            if a.json {
                out = serde_json::to_string_pretty(&f).unwrap();
            } else {
                for x in &f {
                    writeln!(out, "{:<4} {}: {}", x.level, x.id, x.msg).unwrap();
                }
                write!(
                    out,
                    "\nready: {} ({fails} to fix, {asks} to answer)",
                    if fails + asks > 0 { "no" } else { "yes" }
                )
                .unwrap();
            }
            Ok((out, i32::from(fails + asks > 0)))
        }
        "questions" => {
            let file = arg.map_or(default.clone(), PathBuf::from);
            let missing: Vec<(String, String)> = if arg.is_some() || file.exists() {
                judge_answers(&load(&file)?.0, today)
                    .into_iter()
                    .filter(|x| x.level == "ASK")
                    .map(|x| (x.id, x.msg))
                    .collect()
            } else {
                questions().into_iter().map(|(k, q)| (k.to_string(), q)).collect()
            };
            if a.json {
                let v: Vec<Value> = missing.iter().map(|(id, msg)| serde_json::json!({"id": id, "msg": msg})).collect();
                out = serde_json::to_string_pretty(&v).unwrap();
            } else {
                writeln!(out, "{} for you:", plural(missing.len(), "question", "questions")).unwrap();
                for (i, (id, msg)) in missing.iter().enumerate() {
                    writeln!(out, "{:>2}. [{id}] {msg}", i + 1).unwrap();
                }
            }
            Ok((out.trim_end().to_string(), 0))
        }
        "screen" => {
            let arg = arg.ok_or("usage: screen <screen.json> [--answers file]")?;
            let s: Value = serde_json::from_str(&read(arg)?).map_err(|e| format!("screen: not JSON: {e}"))?;
            let fields: Vec<(String, String)> = s
                .get("fields")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .map(|f| {
                    let t = |k| match f.get(k) {
                        Some(Value::String(s)) => s.clone(),
                        None | Some(Value::Null) => String::new(),
                        Some(x) => x.to_string(), // a screen file may hold a number
                    };
                    (t("label"), t("value"))
                })
                .collect();
            let r = judge_screen(&fields, &load(&file_of())?.0);
            if a.json {
                out = serde_json::to_string_pretty(&r).unwrap();
            } else {
                for x in &r {
                    writeln!(out, "{:<8} {}: {}", x.level, x.label, x.msg).unwrap();
                }
            }
            let bad = r.iter().any(|x| x.level == "MISMATCH" || x.level == "EMPTY");
            Ok((out.trim_end().to_string(), i32::from(bad)))
        }
        "template" => {
            let mut text = String::from(
                "# Citizenship answers. Fill it, run `put <this file>` (sealed in the vault), then delete it.\n# TOML: dates are \"YYYY-MM-DD\", lists that do not apply are [], tables like name = { family = \"...\", given = \"...\" }.\n",
            );
            for (k, q) in questions() {
                write!(text, "\n# {q}\n# {k} = \n").unwrap();
            }
            let Some(o) = &a.out else { return Ok((text.trim_end().to_string(), 0)) };
            // The scratch file will hold ID numbers: mode 600 from its first byte, never over a file.
            let mut opts = std::fs::OpenOptions::new();
            opts.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                opts.mode(0o600);
            }
            let mut f = opts.open(o).map_err(|e| format!("template: {e}"))?;
            std::io::Write::write_all(&mut f, text.as_bytes()).map_err(|e| format!("template: {e}"))?;
            chmod600(Path::new(o))?;
            Ok((format!("template: wrote {o} (mode 600); fill it, then run `put {o}`"), 0))
        }
        "put" => {
            let arg = arg.ok_or("usage: put <answers.toml> [--answers file]")?;
            let p = PathBuf::from(arg);
            // put deletes its input, so the draft or anything in its folder is refused first.
            let real = std::fs::canonicalize(&p).unwrap_or(p.clone());
            let home = std::fs::canonicalize(&dir).unwrap_or(dir.clone());
            let in_dir = inside(&real, &home);
            if sealed(&p) || in_dir {
                return Err(format!(
                    "put: {}; give a scratch TOML file outside it",
                    if in_dir { "refused a file in the citizenship folder" } else { "refused a sealed .sqv file" }
                ));
            }
            if sealed(&real) {
                return Err(format!("put: {arg} is a link to a .sqv file, which is already sealed; nothing to put"));
            }
            // A folder with mode 600 cannot be opened, so it is refused before that.
            if p.exists() && !p.is_file() {
                return Err(format!("put: {arg} is not a file"));
            }
            // The scratch file holds ID numbers in plain text: removed once they are sealed. On an
            // error it may be the only copy of what the owner typed, so it stays, mode 600.
            let r = (|| -> Result<String, String> {
                chmod600(&p)?;
                let part = draft::parse_toml(&read(arg)?)?;
                check_part(&part)?;
                let file = write_file()?;
                let before = read_answers(&file)?;
                let keys: Vec<String> = part.keys().filter(|k| !k.starts_with('_')).cloned().collect();
                let mut next = before.clone();
                upgrade_marks(&mut next, &vault::ensure_key()?);
                let mut src = before.get("_sources").and_then(Value::as_object).cloned().unwrap_or_default();
                for k in &keys {
                    // A section (a table) merges key by key, so a file with one key of
                    // `[taxes]` keeps the others. Lists and plain values are replaced whole.
                    let v = match (before.get(k), &part[k]) {
                        (Some(Value::Object(old)), Value::Object(new)) => {
                            let mut m = old.clone();
                            m.extend(new.clone());
                            Value::Object(m)
                        }
                        (_, new) => new.clone(),
                    };
                    next.insert(k.clone(), v);
                    src.insert(k.clone(), Value::String("owner".into()));
                }
                next.insert("_sources".into(), Value::Object(src));
                // A row this `put` takes out is answered, and stays out after a loss.
                c::note_gone(&before, &mut next);
                c::settle_rows(&mut next, &keys);
                // The owner's own trips answer what the nomads files showed before.
                if keys.iter().any(|k| k == "trips") {
                    settle_nomads(&before, &mut next, today);
                    next.insert("_put_day".into(), today.into());
                }
                let key = vault::ensure_key()?;
                let taken = drop_stale(&mut next, &key);
                let shared = keys.iter().any(|k| k == "trips") && shared_day_warning(&next, today).is_some();
                if shared || next.contains_key("_taken") {
                    rederive(&mut next, today, &key);
                }
                let v = keep_version(&file, 100)?;
                write_answers(&file, &next)?;
                let mut said = format!(
                    "put: {}{}",
                    if keys.is_empty() { "nothing".into() } else { keys.join(", ") },
                    if v.is_some() { " (old draft kept)" } else { "" }
                );
                let put = |key: &str| keys.iter().any(|k| k == key);
                let stays = if put("trips") { answered_warnings(&next, today) } else { Vec::new() };
                // Each of these changes the day count, so it can come to need the shared days.
                let shared = ["trips", "sign_date", "pr_date", "temp_periods"]
                    .into_iter()
                    .any(put)
                    .then(|| shared_day_warning(&next, today))
                    .flatten();
                let years = keys
                    .iter()
                    .filter(|k| odd_day(k, &part[k.as_str()]))
                    .map(|k| format!("{k}: a date here is not a day from 1900 to 2100: check it"));
                if let Some(why) = taken {
                    write!(said, "\nthe worked-out sign day was taken away: {why}").unwrap();
                }
                for w in years.chain(stays).chain(shared) {
                    write!(said, "\nwarning: {w}").unwrap();
                }
                Ok(said)
            })();
            match r {
                Ok(s) => {
                    // Through a link: the real file holds the ID numbers, so it goes first.
                    let mut gone = std::fs::remove_file(&real);
                    // While the real file stays, the link stays too: it is how to find it.
                    let through = real != p && p.is_symlink();
                    let stays = if through && gone.is_err() { real.display().to_string() } else { arg.to_string() };
                    if through && gone.is_ok() {
                        gone = std::fs::remove_file(&p);
                    }
                    Ok(match gone {
                        Ok(()) => (s, 0),
                        Err(e) => (
                            format!("{s}\nThe answers are sealed, but {stays} could not be deleted ({e}). It holds them in plain text. Delete it yourself."),
                            1,
                        ),
                    })
                }
                Err(e) if p.is_file() => {
                    let mode = if chmod600(&p).is_ok() { "mode 600" } else { "could not set mode 600" };
                    Err(format!("put: {e}\nThe file is still at {arg} ({mode}). Fix it and run `put` again, or delete it."))
                }
                Err(e) => Err(format!("put: {e}")),
            }
        }
        "show" => {
            // Only --reveal, in the owner's own terminal, after the owner types "reveal".
            if a.reveal && !owner.terminal {
                return Err("show --reveal: only in your own terminal; nothing was shown".into());
            }
            let file = arg.map_or(default.clone(), PathBuf::from);
            // With no draft there is nothing to reveal, so the owner is not asked.
            if a.reveal && file.exists() {
                confirm_owner("show --reveal")?;
            }
            let ans = load(&file)?.0;
            let mut reveal = false;
            if a.reveal {
                let line = (owner.ask)("ID numbers will show on this screen. Type \"reveal\" to go on");
                reveal = line.is_some_and(|l| l.trim() == "reveal");
            }
            let (shown, hidden) = if reveal { (ans, 0) } else { masked(&ans) };
            let said = load(&file)?.0;
            out = draft::to_toml(&shown);
            // The same lines as `answers`, so that `show` is never silent about them.
            for w in [
                shared_day_warning(&said, today),
                presence_unknown(&said),
                police_countries(&said).unknown,
            ]
            .into_iter()
            .flatten()
            {
                writeln!(out, "# {w}").unwrap();
            }
            if hidden > 0 {
                writeln!(out, "# {} not shown: paperbeaver does not know the field or its form", plural(hidden, "value is", "values are")).unwrap();
            }
            if !reveal {
                out.push_str("# ID numbers are hidden: to see them, run `show --reveal` in your own terminal");
            }
            Ok((out.trim_end().to_string(), 0))
        }
        "collect" => {
            let kind = arg.unwrap_or("");
            let files = &a.pos[2.min(a.pos.len())..];
            if !KINDS.contains(&kind) || files.is_empty() {
                return Err(format!("usage: collect <{}> <file...>", KINDS.join("|")));
            }
            let file = write_file()?;
            collect_into(&file, kind, files, today, &mut out)?;
            Ok((out.trim_end().to_string(), 0))
        }
        "collect-all" => {
            let src = arg.ok_or("usage: collect-all <dir>")?;
            let mut all: Vec<String> = std::fs::read_dir(src)
                .map_err(|e| format!("cannot read {src}: {e}"))?
                .flatten()
                .map(|e| e.path().to_string_lossy().to_string())
                .collect();
            all.sort();
            let file = write_file()?;
            let folder = |f: &String| Path::new(f).is_dir() && !f.to_lowercase().ends_with(".csv");
            for f in all.iter().filter(|f| folder(f) && KINDS.iter().any(|k| matches_kind(k, f))) {
                writeln!(out, "note: {} is a folder: its files were not read", file_name(f)).unwrap();
            }
            // A file that cannot be read fails the run, but only after the other kinds.
            let mut failed = vec![];
            for kind in KINDS {
                // The lease and LinkedIn readers name a bad file themselves.
                let lists = matches!(*kind, "leases" | "linkedin");
                let files: Vec<String> = all.iter().filter(|f| !folder(f) && matches_kind(kind, f))
                    .filter(|f| lists || read(f).map_err(|e| failed.push(e)).is_ok()).cloned().collect();
                if !files.is_empty() {
                    match collect_into(&file, kind, &files, today, &mut out) {
                        // A file with nothing readable must not stop the kinds after it.
                        Err(e) if e.starts_with(NO_STAYS) || e.starts_with(NO_ROWS) => writeln!(out, "note: {e}").unwrap(),
                        Err(e) if e.starts_with("cannot read ") => failed.push(e),
                        r => r?,
                    }
                }
            }
            if !failed.is_empty() {
                return Err(format!("{out}{}", failed.join("; ")));
            }
            Ok((out.trim_end().to_string(), 0))
        }
        "status" => {
            let rows = status(&read_answers(&file_of())?, today);
            let cv = coverage(&rows);
            if a.json {
                out = serde_json::to_string_pretty(&serde_json::json!({"rows": rows, "coverage": cv})).unwrap();
            } else {
                for r in &rows {
                    let src = if r.source.is_empty() { String::new() } else { format!(" [{}]", r.source) };
                    let note = if r.note.is_empty() { String::new() } else { format!(": {}", r.note) };
                    writeln!(out, "{:<7} {}{src}{note}", r.state, r.id).unwrap();
                }
                write!(out, "\nfacts filled: {}/{} ({}%), passing: {}/{}", cv.filled, cv.facts, cv.pct, cv.done, cv.facts).unwrap();
            }
            Ok((out, 0))
        }
        "police" => {
            let ans = read_answers(&file_of())?;
            let police = police_countries(&ans);
            for (c, l) in &police.need {
                writeln!(out, "{c}: needed (last stay ends {l}); issue after that day or within 6 months of signing").unwrap();
            }
            match police.unknown {
                Some(why) => out.push_str(&why),
                None if police.need.is_empty() => {
                    out = "no police certificate needed (no 183+ days in a row abroad in the last 4 years, from 18)".into();
                }
                None => {}
            }
            if let Some(w) = country_warning(&ans, today) {
                out = format!("{}\n{w}", out.trim_end());
            }
            // Certificates follow from where the owner was, at home or on a trip.
            let fails = judge_answers(&ans, today);
            let open_home = c::row_fails(&ans).iter().any(|f| f.0 == "addresses");
            for (id, open) in [("trips", false), ("addresses", open_home)] {
                if open || (id == "trips" && fails.iter().any(|f| f.id == id && f.level == "FAIL")) {
                    out = format!("{}\nnot final: `answers` does not accept the {id} yet", out.trim_end());
                }
            }
            Ok((out.trim_end().to_string(), 0))
        }
        "versions" => {
            let file = file_of();
            let v = list_versions(&file);
            out = if v.is_empty() { "no versions yet".into() } else { v.join("\n") };
            write!(out, "\n(in {})", versions_dir(&file).display()).unwrap();
            Ok((out, 0))
        }
        "restore" => {
            let had_draft = file_of().exists();
            let file = write_file()?;
            let name = arg.filter(|n| list_versions(&file).iter().any(|v| v == n)).ok_or("usage: restore <name from versions>")?;
            let mut old = read_answers(&versions_dir(&file).join(name))?;
            // A missing file reads as an empty draft: that is not a current record.
            let current = had_draft.then(|| read_answers(&file).ok()).flatten();
            // It may be the only copy of something: moved aside, never removed.
            let damaged = if had_draft && current.is_none() {
                Some(set_aside(&file)?)
            } else {
                None
            };
            match &current {
                Some(current) => {
                    keep_record(current, &mut old, today);
                    c::keep_unrecorded(&mut old, &kept_versions(&file));
                    keep_version(&file, 100)?;
                }
                // With no draft to read, the kept versions hold what is known.
                None => {
                    // A missing draft was recovered by `write_file`.
                    if !file.exists() {
                        recover(&file, today)?;
                    }
                    keep_record(&read_answers(&file)?, &mut old, today);
                }
            }
            write_answers(&file, &old)?;
            let lost = match (&current, damaged) {
                (Some(_), _) => None,
                (None, Some(at)) => Some(format!(
                    "is damaged and could not be read; it is kept as {}",
                    at.display()
                )),
                (None, None) => Some("is gone".into()),
            };
            out = match lost {
                None => format!("restored {name} (the draft before it is kept too)"),
                Some(lost) => format!(
                    "restored {name}\nthe draft before it {lost}. The record of your files comes from the kept versions, which can miss your last reads: `collect nomads` with the whole file again, and `collect leases` and `collect linkedin` with every file again"
                ),
            };
            // The record of the files stays, so say at once which rows only the list has,
            // and what the older trips miss.
            for (answer, msg) in c::row_fails(&old) {
                write!(out, "\n{answer}: {msg}").unwrap();
            }
            for f in judge_answers(&old, today) {
                if f.id == "trips" && f.level == "FAIL" {
                    write!(out, "\ntrips: {}", f.msg).unwrap();
                }
            }
            for w in answered_warnings(&old, today)
                .into_iter()
                .chain(shared_day_warning(&old, today))
            {
                write!(out, "\ntrips: {w}").unwrap();
            }
            Ok((out, 0))
        }
        "proof" => {
            let (Some(key), Some(image), Some(source)) = (arg, a.pos.get(2), a.source.as_deref()) else {
                return Err("usage: proof <question> <image> --source '<where it was taken>' [--url u] [--note n]".into());
            };
            let name = add_proof(&write_file()?, key, Path::new(image), source, a.url.as_deref(), a.note.as_deref(), today)
                .map_err(|e| format!("proof: {e}"))?;
            Ok((format!("{key}: proof kept ({name}); run report to see it"), 0))
        }
        "report" => {
            let file = file_of();
            // With no draft there is nothing to show, so the owner is not asked.
            load_exists(&file)?;
            // No terminal needed, so the agent can run it: the owner answers on screen.
            confirm_owner("report")?;
            let ans = read_answers(&file)?;
            let rows = status(&ans, today);
            let cv = coverage(&rows);
            let mut images: Vec<(String, String)> = vec![];
            let mut missing = 0;
            let proofs = ans.get("_proofs").and_then(Value::as_object).cloned().unwrap_or_default();
            for p in proofs.values().filter_map(Value::as_array).flatten() {
                let Some(name) = p.get("image").and_then(Value::as_str) else { continue };
                match read_proof(&file, name)? {
                    Some(bytes) => {
                        let mime = match name.rsplit('.').next().unwrap_or("") {
                            "png" => "image/png",
                            "jpg" => "image/jpeg",
                            "webp" => "image/webp",
                            "gif" => "image/gif",
                            _ => "application/octet-stream",
                        };
                        images.push((name.to_string(), format!("data:{mime};base64,{}", base64(&bytes))));
                    }
                    None => missing += 1,
                }
            }
            let police = police_countries(&ans);
            let html = evidence_page(&EvidenceInput {
                answers: &ans,
                rows: &rows,
                coverage: &cv,
                police,
                images: &images,
                today,
            });
            let folder = crate::paperwork::vault::private_dir(
                &crate::paths::private_root(),
                crate::paperwork::vault::folder_of(&file),
            )?;
            remove_old_temps(&folder);
            let page = folder.join("evidence.html");
            write_private(&page, html.as_bytes())?;
            // The page holds every answer in plain text: a detached timer removes it.
            let t = ttl();
            start_removal(SHELL, t, &page)?;
            writeln!(out, "report: {}", page.display()).unwrap();
            write!(
                out,
                "facts filled {}/{} ({}%), {} screenshot(s){}; open it in your browser on this Mac within {} minutes (then it is removed; run report again)",
                cv.filled,
                cv.facts,
                cv.pct,
                images.len(),
                if missing > 0 { format!(", {missing} missing") } else { String::new() },
                (t as f64 / 60.0).round()
            )
            .unwrap();
            Ok((out, 0))
        }
        _ => Err(
            "usage: paperbeaver citizenship <answers|questions|screen|template|put|show|collect|collect-all|status|police|versions|restore|proof|report>"
                .into(),
        ),
    }
}

/// New file, then rename (a reader never sees half), mode 600.
fn write_private(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    let err = |e: std::io::Error| format!("cannot write {}: {e}", path.display());
    let written = (|| {
        let mut f = o.open(&tmp).map_err(err)?;
        std::io::Write::write_all(&mut f, bytes).map_err(err)?;
        chmod600(&tmp)?;
        std::fs::rename(&tmp, path).map_err(err)
    })();
    if written.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    written
}

pub fn base64(b: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(b.len().div_ceil(3) * 4);
    for ch in b.chunks(3) {
        let n = (u32::from(ch[0]) << 16)
            | (u32::from(*ch.get(1).unwrap_or(&0)) << 8)
            | u32::from(*ch.get(2).unwrap_or(&0));
        for i in 0..4 {
            if i <= ch.len() {
                s.push(T[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                s.push('=');
            }
        }
    }
    s
}

fn matches_kind(kind: &str, path: &str) -> bool {
    let name = Path::new(path)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let re = |r: &str| {
        regex::Regex::new(&format!("(?i){r}"))
            .unwrap()
            .is_match(&name)
    };
    match kind {
        "pr-card" => re(r"pr.?card|copr"),
        "passport" => re("passport"),
        "id" => re(r"licen[cs]e|health|photo.?card"),
        "marital" => re("separation|divorce|marriage|marital"),
        "language" => re("language|celpip|ielts|tef|tcf|pte"),
        "leases" => re("lease") || (re(r"^(home|past)?.?addresses?\b") && !re("email")),
        "linkedin" => re("positions|education|email addresses|phonenumbers|linkedin"),
        "nomads" => re("nomad"),
        "cra" => re("cra|tax|assessment"),
        _ => false,
    }
}

/// What the files of one nomads collect showed, also when the collect fails.
#[derive(Default)]
struct Shown {
    stays: Vec<c::Stay>,
    unread: Vec<c::Unread>,
    noted: Vec<String>,
    /// What each lease or LinkedIn file gave.
    files: Vec<c::FileRead>,
    /// Paths with no rows to record: contact files, and the names of links that read.
    fine: Vec<String>,
}

fn file_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default()
}

fn say_unread(kind: &str, unread: &[c::Unread], out: &mut String) {
    if !unread.is_empty() {
        let rows: Vec<&str> = unread.iter().map(|u| u.note.as_str()).collect();
        writeln!(out, "{kind}: not read: {}", rows.join("; ")).unwrap();
    }
}

/// Lease and LinkedIn files, one by one: each keeps its own rows. A file that is not UTF-8
/// text is named like a row that is not read, so the other files are still read.
fn read_lists(
    kind: &str,
    files: &[String],
    shown: &mut Shown,
    out: &mut String,
) -> Result<(Partial, Option<bool>), String> {
    let mut contact = vec![];
    for f in files {
        let name = file_name(f);
        // The folder's full path and the name the person gave, not where a link points.
        let dir = Path::new(f).parent().filter(|p| !p.as_os_str().is_empty());
        let dir = std::fs::canonicalize(dir.unwrap_or(Path::new(".")));
        let given = dir.map_or_else(|_| f.into(), |d| d.join(&name));
        let given = given.to_string_lossy().to_string();
        let bytes = match std::fs::read(f) {
            Ok(b) => b,
            // A broken link or a folder is there but cannot be read: it is named like a
            // bad file, and the files after it are read.
            Err(_) if Path::new(f).symlink_metadata().is_ok() => {
                let why = "cannot be read: a folder, a broken link or no permission";
                shown.files.push(c::FileRead {
                    path: given,
                    kind: kind.into(),
                    rows: vec![],
                    unread: vec![c::whole_file(format!("{name} ({why})"), name.as_bytes())],
                });
                continue;
            }
            Err(e) => return Err(cannot_read(f, e)),
        };
        let not_csv = if bytes.starts_with(b"%PDF") {
            Some("a PDF, not a CSV file: write its rows as CSV")
        } else if bytes.starts_with(b"PK\x03\x04") {
            Some("a ZIP or spreadsheet file, not a CSV file: unzip it, or save it as CSV")
        } else if std::str::from_utf8(&bytes).is_err() {
            Some("not UTF-8 text: save it as UTF-8 CSV")
        } else {
            None
        };
        let problem = not_csv.map(|why| c::whole_file(format!("{name} ({why})"), &bytes));
        let text = match problem {
            Some(_) => String::new(),
            None => String::from_utf8_lossy(&bytes).into_owned(),
        };
        // The full path tells apart two files with one name.
        let path = std::fs::canonicalize(f)
            .map_or_else(|_| f.clone(), |p| p.to_string_lossy().to_string());
        // It reads now, so an earlier "cannot be read" note for this name goes.
        if given != path {
            shown.fine.push(given);
        }
        let read = match (problem, kind) {
            (Some(u), _) => Some((vec![], vec![u])),
            (None, "leases") => Some(c::lease_rows(&name, &text)),
            (None, _) => c::linkedin_rows(&name, &text),
        };
        match read {
            Some((rows, unread)) => shown.files.push(c::FileRead {
                path,
                kind: kind.into(),
                rows,
                unread,
            }),
            None => {
                shown.fine.push(path);
                contact.push((name, text));
            }
        }
    }
    let unread: Vec<c::Unread> = shown.files.iter().flat_map(|f| f.unread.clone()).collect();
    say_unread(kind, &unread, out);
    for f in &shown.files {
        let cells = f.rows.iter().flat_map(|r| r.other.values());
        let all = Vec::from_iter(std::collections::BTreeSet::from_iter(
            cells.map(|c| c.0.as_str()),
        ))
        .join(", ");
        if !all.is_empty() {
            let name = file_name(&f.path);
            writeln!(out, "note: not read in {name}: {all}. If one holds a part of the home, put it in address, province or postal_code.").unwrap();
        }
    }
    for f in shown.files.iter().filter(|f| f.rows.is_empty()) {
        let name = file_name(&f.path);
        if holds_rows(kind, &name) {
            writeln!(
                out,
                "{kind}: no readable row in {name}, so what it gave before was kept"
            )
            .unwrap();
        }
    }
    let part = if kind == "linkedin" {
        c::parse_linkedin_contact(&contact)
    } else {
        Partial::new()
    };
    Ok((part, None))
}

/// The files that hold rows and gave none, when no other file gave one either.
fn nothing_read(kind: &str, shown: &Shown) -> Vec<String> {
    if shown.files.iter().any(|f| !f.rows.is_empty()) {
        return vec![];
    }
    shown
        .files
        .iter()
        .map(|f| file_name(&f.path))
        .filter(|name| holds_rows(kind, name))
        .collect()
}

/// A file with another name is named, but it is not one of the tables.
fn holds_rows(kind: &str, name: &str) -> bool {
    let n = name.to_lowercase();
    kind == "leases" || n.contains("positions") || n.contains("education")
}

fn collect_part(
    kind: &str,
    files: &[String],
    cur: &Answers,
    today: &str,
    shown: &mut Shown,
    out: &mut String,
) -> Result<(Partial, Option<bool>), String> {
    if matches!(kind, "leases" | "linkedin") {
        return read_lists(kind, files, shown, out);
    }
    let texts: Vec<String> = files.iter().map(|f| read(f)).collect::<Result<_, _>>()?;
    let joined = texts.join("\n");
    let one = |p: Partial| Ok((p, None));
    match kind {
        "pr-card" => Ok(c::parse_pr_card(&joined, today)),
        "passport" => {
            // Several passports: one file each.
            let (mut ps, mut st, mut bad) = (vec![], vec![], false);
            for t in &texts {
                let (p, v) = c::parse_passport(t, today);
                bad |= v == Some(false);
                for (k, dst) in [("passports", &mut ps), ("other_status", &mut st)] {
                    if let Some(Value::Array(a)) = p.get(k) {
                        dst.extend(a.iter().cloned());
                    }
                }
            }
            let mut p = Partial::new();
            if !ps.is_empty() {
                p.insert("passports".into(), Value::Array(ps));
            }
            if !st.is_empty() {
                p.insert("other_status".into(), Value::Array(st));
            }
            Ok((p, bad.then_some(false)))
        }
        "id" => one(c::parse_id(&joined)),
        "marital" => one(c::parse_marital(&joined)),
        "language" => one(c::parse_language(&joined)),
        "cra" => one(c::parse_cra(&joined)),
        _ => {
            let mut stays = vec![];
            let mut empty = None;
            for (f, t) in files.iter().zip(&texts) {
                let read = c::parse_nomads(t)?;
                let name = Path::new(f)
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                shown.unread.extend(read.unread.into_iter().map(|mut u| {
                    u.note = format!("{name} {}", u.note);
                    // With no day read, two rows can look alike: the place tells them apart.
                    if u.from.is_none() && u.to.is_none() {
                        u.id = format!("{} {}", u.note, u.id);
                    }
                    u
                }));
                shown
                    .noted
                    .extend(read.noted.iter().map(|s| format!("{name} {s}")));
                shown.stays.extend(read.stays.iter().cloned());
                // No readable stay is a file this reader does not know, never "no trips":
                // saving the other files alone could drop trips.
                if read.stays.is_empty() {
                    empty.get_or_insert(name);
                }
                stays.extend(read.stays);
            }
            let rows: Vec<&str> = shown
                .unread
                .iter()
                .map(|u| u.note.as_str())
                .chain(shown.noted.iter().map(String::as_str))
                .collect();
            if !rows.is_empty() {
                writeln!(out, "nomads: not read: {}", rows.join("; ")).unwrap();
            }
            if let Some(name) = empty {
                let named = if rows.is_empty() {
                    String::new()
                } else {
                    format!("; not read: {}", rows.join("; "))
                };
                return Err(format!(
                    "{NO_STAYS} in {name}, so the saved trips were kept{named}; the file needs start, end and country columns (to say you took no trips, `put` a file with `trips = []`)"
                ));
            }
            stays.sort_by(|x, y| x.from.cmp(&y.from));
            let mut p = Partial::new();
            p.insert("trips".into(), Value::Array(c::trips_from_stays(&stays)));
            match cur.get("pr_date").and_then(Value::as_str) {
                Some(pr) => {
                    p.insert("temp_periods".into(), Value::Array(c::temp_from_stays(&stays, pr)));
                }
                None => writeln!(out, "note: no PR date yet; collect the PR card, then nomads again for time before PR").unwrap(),
            }
            one(p)
        }
    }
}

/// The fields of a draft that hold a day.
const DAY_FIELDS: &[&str] = &[
    "birth_date",
    "pr_date",
    "sign_date",
    "from",
    "to",
    "left",
    "returned",
    "issued",
    "expires",
];

/// A day field in a typed value that holds no day a count can use.
fn odd_day(key: &str, v: &Value) -> bool {
    match v {
        Value::Array(a) => a.iter().any(|x| odd_day(key, x)),
        Value::Object(o) => o.iter().any(|(k, x)| odd_day(k, x)),
        _ => {
            // Inside a row an empty day is a missing one, and "present" is an end day.
            let fine = !key.ends_with("_date")
                && (v.is_null() || v == "" || (key == "to" && v == "present"));
            !fine && DAY_FIELDS.contains(&key) && day_fault(Some(v)).is_some()
        }
    }
}

/// A sign day the tool worked out may depend on a day that two new trips share: work it
/// out again. A day the owner wrote is kept by `merge`.
fn rederive(next: &mut Answers, today: &str, key: &[u8; 32]) {
    let mut derived = c::derive(next, &[], today, key);
    derived.retain(|k, _| matches!(k.as_str(), "sign_date" | "police_certificates"));
    *next = merge(next, &derived, "derived", Some(today), key).0;
    draft::flag_taken(next, false);
}

/// Reads the files of one kind into the draft. What the nomads files showed is saved with
/// it, in the same write, so `answers` cannot say ready without it.
fn collect_into(
    file: &Path,
    kind: &str,
    files: &[String],
    today: &str,
    out: &mut String,
) -> Result<(), String> {
    let cur = read_answers(file)?;
    let mut shown = Shown::default();
    let read = collect_part(kind, files, &cur, today, &mut shown, out);
    let nomads = (kind == "nomads").then_some(&shown);
    match read {
        Ok((part, valid)) => {
            let empty = nothing_read(kind, &shown);
            let kept = part.is_empty() && !empty.is_empty();
            apply(file, kind, &part, valid, (nomads, &shown), today, out)?;
            if kept {
                // The output is dropped with an error, so the reasons go in the error.
                let why: Vec<&str> = shown
                    .files
                    .iter()
                    .flat_map(|f| f.unread.iter().map(|u| u.note.as_str()))
                    .collect();
                let why = if why.is_empty() {
                    String::new()
                } else {
                    format!("; not read: {} (`answers` names them too)", why.join("; "))
                };
                return Err(format!(
                    "{NO_ROWS} in {}, so the saved list was kept{why}",
                    empty.join(", ")
                ));
            }
            Ok(())
        }
        Err(e) => {
            if nomads.is_some_and(|s| !s.stays.is_empty() || !s.unread.is_empty()) {
                let mut next = cur.clone();
                note_nomads(&cur, &mut next, &shown, today, out);
                write_answers(file, &next)?;
            }
            Err(e)
        }
    }
}

/// The nomads ledger. `_shown`: each stay abroad the files showed since the last `put` of
/// trips (`answers` fails while the saved trips do not cover one). `_unread`: rows not read
/// (fail). `_settled` and `_settled_rows`: what a `put` answered (warns while the saved trips
/// do not cover it). `_noted`: warns. `_seen`: every stay ever read. `_reader`: which reader read the
/// saved trips. `_files`: the rows of each lease and LinkedIn
/// file (see `collect::record`). `_files_for`: the lists that record holds something for.
const LEDGER: &[&str] = &[
    "_shown",
    "_unread",
    "_noted",
    "_settled",
    "_settled_rows",
    "_seen",
    "_reader",
    "_taken",
    "_files",
    "_files_for",
];

fn entries(a: &Answers, k: &str) -> Vec<Value> {
    a.get(k)
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn set_entries(a: &mut Answers, k: &str, v: Vec<Value>) {
    if v.is_empty() {
        a.remove(k);
    } else {
        a.insert(k.into(), Value::Array(v));
    }
}

fn text<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

fn same_days(a: &Value, b: &Value) -> bool {
    text(a, "from") == text(b, "from") && text(a, "to") == text(b, "to")
}

/// The answered stays, with the country the last file named. Days stay the key: where a
/// newer record names a country these days did not have, its countries replace the old.
fn latest_country(settled: Vec<Value>, newer: &[Value]) -> Vec<Value> {
    let named = |v: &Value| country_name(text(v, "country"));
    let mut out: Vec<Value> = vec![];
    for old in &settled {
        let now: Vec<&Value> = newer
            .iter()
            .filter(|n| same_days(n, old) && !text(n, "country").is_empty())
            .collect();
        let changed = now.iter().any(|n| {
            !settled
                .iter()
                .any(|s| same_days(s, n) && named(s) == named(n))
        });
        if !changed {
            out.push(old.clone());
            continue;
        }
        for n in now {
            let mut v = old.clone();
            v["country"] = n["country"].clone();
            if !out.contains(&v) {
                out.push(v);
            }
        }
    }
    out
}

/// The id of a row a `put` answered. Older drafts kept the id alone.
fn answered_id(v: &Value) -> &str {
    v.as_str().unwrap_or_else(|| text(v, "id"))
}

/// The stays abroad shown so far. A draft from before the ledger has them in its trips.
fn shown_stays(a: &Answers, today: &str) -> Vec<Value> {
    use serde_json::json;
    let from_nomads = a.get("_sources").map(|s| text(s, "trips")) == Some("nomads");
    if a.contains_key("_shown") || a.contains_key("_settled") || !from_nomads {
        return entries(a, "_shown");
    }
    let seen = a.get("_collected").map_or("", |c| text(c, "trips"));
    let seen = if seen.is_empty() { today } else { seen };
    let mut out = vec![];
    for t in entries(a, "trips") {
        let stays = match t.get("stays").and_then(Value::as_array) {
            Some(s) if !s.is_empty() => s.clone(),
            _ => vec![
                json!({"from": text(&t, "left"), "to": text(&t, "returned"), "country": text(&t, "country")}),
            ],
        };
        for s in stays {
            out.push(json!({"from": text(&s, "from"), "to": text(&s, "to"), "country": text(&s, "country"), "seen": seen}));
        }
    }
    out
}

/// The one rule that lets a stay answer a row not read, or a planned end: the stay was never
/// read before, and it agrees with every day, country and city the row or plan gave. Days
/// written the wrong way round agree either way. Anything else waits for a `put`.
fn answers_it(
    s: &c::Stay,
    known: &[Value],
    (from, to): (Option<&str>, Option<&str>),
    country: &str,
    city: &str,
) -> bool {
    let days = match (from, to) {
        (Some(a), Some(b)) => (s.from.as_str(), s.to.as_str()) == (a.min(b), a.max(b)),
        (Some(a), None) => s.from == a,
        (None, Some(b)) => s.to == b,
        (None, None) => false,
    };
    let agrees = |given: &str, read: &str| given.is_empty() || given.eq_ignore_ascii_case(read);
    let new = !known.iter().any(|k| {
        text(k, "from") == s.from && text(k, "to") == s.to && agrees(text(k, "country"), &s.country)
    });
    days && new && agrees(country, &s.country) && agrees(city, s.city.as_deref().unwrap_or(""))
}

/// Adds what one collect showed to the ledger. Nothing is forgotten, except a planned end
/// (after the day it was shown) or a row not read, once `answers_it` says so.
fn note_nomads(before: &Answers, next: &mut Answers, now: &Shown, today: &str, out: &mut String) {
    use serde_json::json;
    let same = |v: &Value, s: &c::Stay| text(v, "from") == s.from && text(v, "to") == s.to;
    let mut shown = shown_stays(before, today);
    let settled = entries(before, "_settled");
    let mut known = entries(before, "_seen");
    known.extend(shown.iter().chain(&settled).cloned());

    shown.retain(|old| {
        let planned = text(old, "to") > text(old, "seen");
        !planned
            || now.stays.iter().any(|s| same(old, s))
            || !now.stays.iter().any(|s| {
                s.to.as_str() < text(old, "to")
                    && answers_it(
                        s,
                        &known,
                        (Some(text(old, "from")), None),
                        text(old, "country"),
                        text(old, "city"),
                    )
            })
    });
    let mut seen = entries(before, "_seen");
    for s in &now.stays {
        let v = json!({"from": s.from, "to": s.to, "country": s.country});
        if !seen.contains(&v) {
            seen.push(v);
        }
    }
    for s in now.stays.iter().filter(|s| !c::canada(Some(&s.country))) {
        if settled.iter().any(|v| same(v, s)) {
            continue;
        }
        shown.retain(|v| !same(v, s));
        let mut v = json!({"from": s.from, "to": s.to, "country": s.country, "seen": today});
        if let Some(city) = &s.city {
            v["city"] = json!(city);
        }
        shown.push(v);
    }
    shown.sort_by(|a, b| text(a, "from").cmp(text(b, "from")));

    let mut unread: Vec<c::Unread> = entries(before, "_unread")
        .into_iter()
        .filter_map(|v| serde_json::from_value(v).ok())
        .collect();
    unread.retain(|u| {
        !now.stays.iter().any(|s| {
            let days = (u.from.as_deref(), u.to.as_deref());
            answers_it(s, &known, days, &u.country, &u.city)
        })
    });
    let mut answered = entries(before, "_settled_rows");
    let noted = now.noted.clone();
    for u in &now.unread {
        // A row a `put` answered stays answered; `answered_warnings` says if trips cover it.
        if let Some(v) = answered.iter_mut().find(|v| answered_id(v) == u.id) {
            // An older version kept the id alone: the row is read again, so keep it whole.
            if v.is_string() || text(v, "note") == OLDER_ROW {
                *v = json!(u);
            }
            continue;
        }
        unread.retain(|x| x.id != u.id);
        unread.push(u.clone());
    }
    set_entries(next, "_settled_rows", answered);

    let read: Vec<Value> = now
        .stays
        .iter()
        .map(|s| json!({"from": s.from, "to": s.to, "country": s.country}))
        .collect();
    set_entries(next, "_settled", latest_country(settled, &read));
    set_entries(next, "_shown", shown);
    set_entries(next, "_unread", unread.iter().map(|u| json!(u)).collect());
    set_entries(
        next,
        "_noted",
        noted.into_iter().map(Value::String).collect(),
    );
    set_entries(next, "_seen", seen);
    if let Some(gone) = uncovered_text(next) {
        writeln!(out, "nomads: your saved trips do not cover: {gone}").unwrap();
    }
}

/// A `put` of the trips answers everything shown before it.
fn settle_nomads(before: &Answers, next: &mut Answers, today: &str) {
    let mut settled = entries(before, "_settled");
    for s in shown_stays(before, today) {
        if !settled.iter().any(|v| same_days(v, &s)) {
            settled.push(s);
        }
    }
    let mut rows = entries(before, "_settled_rows");
    for u in entries(before, "_unread") {
        if !rows.iter().any(|v| answered_id(v) == text(&u, "id")) {
            rows.push(u);
        }
    }
    for k in ["_shown", "_unread", "_noted"] {
        next.remove(k);
    }
    set_entries(next, "_settled", settled);
    set_entries(next, "_settled_rows", rows);
    next.insert("_reader".into(), READER.into());
}

/// True when `file` sits in `folder`. Folders are compared by identity: macOS shows one
/// folder under two paths (`/System/Volumes/Data/...`).
fn inside(file: &Path, folder: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let id = |p: &Path| std::fs::metadata(p).map(|m| (m.dev(), m.ino()));
        if let Ok(want) = id(folder) {
            return file.ancestors().any(|a| id(a).is_ok_and(|x| x == want));
        }
    }
    file.starts_with(folder)
}

/// Moves a damaged draft to a new name beside it.
fn set_aside(file: &Path) -> Result<PathBuf, String> {
    let to = (1..)
        .map(|i| file.with_file_name(format!("damaged-answers-{i:02}.sqv")))
        .find(|p| !p.exists())
        .ok_or("no free name for the damaged draft")?;
    std::fs::rename(file, &to).map_err(|e| format!("cannot keep the damaged draft: {e}"))?;
    Ok(to)
}

/// Both lists, each entry once.
fn union(mut a: Vec<Value>, b: Vec<Value>) -> Vec<Value> {
    for v in b {
        if !a.contains(&v) {
            a.push(v);
        }
    }
    a
}

/// Every kept version that can be read, newest first.
fn kept_versions(file: &Path) -> Vec<Answers> {
    let names = list_versions(file);
    let read = |n: &String| read_answers(&versions_dir(file).join(n)).ok();
    names.iter().rev().filter_map(read).collect()
}

/// The draft is gone (or was just set aside): the next one starts with what the kept
/// versions know, so that no `collect`, `put` or `restore` starts from nothing.
fn recover(file: &Path, today: &str) -> Result<(), String> {
    // Versions that cannot be read are still a loss: both lists are then not read.
    if list_versions(file).is_empty() {
        return Ok(());
    }
    let kept = kept_versions(file);
    let mut base = Answers::new();
    (kept.iter().take(1)).for_each(|newest| keep_record(newest, &mut base, today));
    c::recover(&mut base, &kept);
    write_answers(file, &base)
}

/// `restore` takes the answers from the older draft and keeps both records. Only the older
/// draft's own `put`s still answer: what only the current draft knows is open again.
fn keep_record(current: &Answers, restored: &mut Answers, today: &str) {
    c::keep_rows(current, restored);
    let mut shown = shown_stays(current, today);
    // The older draft keeps its answers, under the countries the files showed last.
    let mut newer = entries(current, "_settled");
    newer.extend(shown.iter().cloned());
    let settled = latest_country(entries(restored, "_settled"), &newer);
    set_entries(restored, "_settled", settled.clone());
    // A reopened stay counts as read today: an old day would make a finished stay a plan
    // again, which a later shorter row may remove.
    for mut s in entries(current, "_settled") {
        s["seen"] = today.into();
        shown.push(s);
    }
    shown.retain(|s| !settled.iter().any(|v| same_days(v, s)));
    let older = latest_country(shown_stays(restored, today), &newer);
    let mut shown = union(older, shown);
    shown.sort_by(|a, b| text(a, "from").cmp(text(b, "from")));

    let rows = entries(restored, "_settled_rows");
    let mut unread = entries(current, "_unread");
    for r in entries(current, "_settled_rows") {
        unread.push(match r {
            Value::String(id) => serde_json::json!({"id": id, "note": OLDER_ROW}),
            row => row,
        });
    }
    unread.retain(|u| !rows.iter().any(|v| answered_id(v) == text(u, "id")));
    for u in entries(restored, "_unread") {
        if !unread.iter().any(|v| text(v, "id") == text(&u, "id")) {
            unread.push(u);
        }
    }

    for k in ["_noted", "_seen"] {
        let both = union(entries(restored, k), entries(current, k));
        set_entries(restored, k, both);
    }
    set_entries(restored, "_shown", shown);
    set_entries(restored, "_unread", unread);
}

fn apply(
    file: &Path,
    kind: &str,
    part: &Partial,
    valid: Option<bool>,
    (nomads, shown): (Option<&Shown>, &Shown),
    today: &str,
    out: &mut String,
) -> Result<(), String> {
    if valid == Some(false) {
        writeln!(out, "{kind}: the machine readable zone fails its check digits: read it again (a letter is misread)").unwrap();
    }
    let before = read_answers(file)?;
    let key = vault::ensure_key()?;
    let (mut base, mut part) = (before.clone(), part.clone());
    if let Some(answer) = match kind {
        "leases" => Some("addresses"),
        "linkedin" => Some("activities"),
        _ => None,
    } {
        c::forget(&mut base, kind, &shown.fine);
        let rows = c::record(&mut base, kind, &shown.files);
        if !rows.is_empty() {
            part.insert(answer.into(), serde_json::Value::Array(rows));
        }
    }
    let (next, mut added, kept) = merge(&base, &part, kind, Some(today), &key);
    // First, so that the day count below knows the rows this collect could not read.
    let mut next = next;
    if let Some(now) = nomads {
        note_nomads(&before, &mut next, now, today, out);
        next.insert("_reader".into(), READER.into());
    }
    c::note_gone(&before, &mut next);
    drop_stale(&mut next, &key);
    let derived = c::derive(&next, &[], today, &key);
    let (mut next, der, _) = merge(&next, &derived, "derived", Some(today), &key);
    added.extend(der.into_iter().map(|k| format!("{k} (derived)")));
    // Held back for a row: the `put` that answers it works the value out.
    let has = |k| next.contains_key(k);
    let day = has("pr_date") && has("trips") && presence_unknown(&next).is_some();
    let police = has("sign_date") && has("trips") && has("addresses");
    let held = day || police && police_countries(&next).unknown.is_some();
    draft::flag_taken(&mut next, held);
    let kept = if kept.is_empty() {
        String::new()
    } else {
        format!("; kept yours: {}", kept.join(", "))
    };
    if added.is_empty() {
        if LEDGER.iter().any(|k| before.get(*k) != next.get(*k)) {
            write_answers(file, &next)?;
        }
        writeln!(out, "{kind}: nothing new{kept}").unwrap();
        return Ok(());
    }
    let v = keep_version(file, 100)?;
    write_answers(file, &next)?;
    writeln!(
        out,
        "{kind}: added {}{kept}{}",
        added.join(", "),
        if v.is_some() { " (old draft kept)" } else { "" }
    )
    .unwrap();
    // A row can leave with its file, or with a file read again under one name. Days only.
    let (changed, gone) = c::removed(&before, &next);
    if !changed.is_empty() {
        writeln!(
            out,
            "{kind}: changed in your list (a detail differs now): {}",
            changed.join("; ")
        )
        .unwrap();
    }
    if !gone.is_empty() {
        writeln!(
            out,
            "{kind}: these rows are not in your list any more: {}",
            gone.join("; ")
        )
        .unwrap();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_timer_that_cannot_start_removes_the_page() {
        let dir = std::env::temp_dir().join(format!("paperbeaver-timer-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let page = dir.join("evidence.html");
        std::fs::write(&page, "synthetic").unwrap();
        let r = start_removal("/nonexistent/shell", 600, &page);
        assert!(r.is_err() && !page.exists(), "{r:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
