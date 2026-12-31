//! The `paperbeaver` command: finds the person's folder, then hands the words to
//! the tracker or the citizenship guide. It always uses the real today: a
//! pinned date could probe the presence count (threat model T4). It logs nothing.

use std::path::{Path, PathBuf};

use serde_json::json;

use crate::paperwork::{citizenship::judge, cli, facts, presence};
use crate::paths;

const HELP: &str = "paperbeaver: Canadian paperwork, private, on this Mac

  bin/paperbeaver                           open the web app (exam trainer and guides)
  bin/paperbeaver listen                    the official audio book in Podcasts
  bin/paperbeaver list                      every process, how far you are, what is next
  bin/paperbeaver steps <process>           the public checklist (citizenship, passport, ...)
  bin/paperbeaver show <process>            your progress; --reveal in a terminal shows dates
  bin/paperbeaver mark <process> <item> <todo|done|na>
  bin/paperbeaver set <process> <field>     enter a private date (terminal only)
  bin/paperbeaver presence <process>        enough days in Canada? yes, no, not certain
  bin/paperbeaver sources --live            re-read every official page we cite
  bin/paperbeaver doctor                    check the sealed folder
  bin/paperbeaver citizenship <verb>        the guided citizenship application
  bin/paperbeaver config [set <key> <value>] settings
  bin/paperbeaver adopt                     copy your sealed files into this repo's private/
  bin/paperbeaver actions --json            every action, for agents
";

/// Every action: name, where it runs, what it does. The web app shows this list
/// and `actions --json` gives it to agents (`tests/action-parity.sh`).
pub const ACTIONS: &[(&str, &str, &str)] = &[
    (
        "listen",
        "agent",
        "Open the official audio book in Podcasts",
    ),
    ("list", "agent", "Show every process and what is next"),
    ("steps", "agent", "Show the public checklist of a process"),
    (
        "show",
        "agent",
        "Show your progress, with private values hidden",
    ),
    ("mark", "agent", "Mark a step done, to do or not needed"),
    (
        "presence",
        "agent",
        "Say if you have enough days in Canada: yes, no or not certain",
    ),
    ("files", "agent", "Count the sealed documents of a process"),
    ("sources", "agent", "Re-read the official pages"),
    ("doctor", "agent", "Check that private files are sealed"),
    (
        "citizenship",
        "agent",
        "Guide and check the citizenship application",
    ),
    ("config", "agent", "Show or change a setting"),
    ("actions", "agent", "List every action"),
    ("set", "terminal", "Enter a private date"),
    ("trip", "terminal", "Add a trip outside Canada"),
    ("untrip", "terminal", "Remove a trip"),
    (
        "temp",
        "terminal",
        "Add time in Canada before permanent residence",
    ),
    (
        "untemp",
        "terminal",
        "Remove time before permanent residence",
    ),
    ("attach", "terminal", "Seal a document"),
    ("export-file", "terminal", "Get a sealed document back"),
    (
        "adopt",
        "terminal",
        "Copy your sealed files into this app's own folder",
    ),
];

type Said = Result<(String, i32), String>;

fn config(args: &[String]) -> Said {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        [] | ["show"] => {
            let mut lines = vec![format!(
                "settings file: {}",
                paths::settings_file().display()
            )];
            for (k, default, help) in paths::SETTINGS {
                let now = paths::setting(k)?.unwrap_or_else(|| format!("{default} (default)"));
                lines.push(format!("{k} = {now}\n  {help}"));
            }
            Ok((lines.join("\n"), 0))
        }
        ["set", key, value] => {
            paths::set_setting(key, value)?;
            Ok((format!("saved {key}"), 0))
        }
        ["unset", key] => {
            paths::set_setting(key, "")?;
            Ok((format!("{key} is back to its default"), 0))
        }
        _ => Ok((
            "usage: paperbeaver config [show | set <key> <value> | unset <key>]".into(),
            2,
        )),
    }
}

/// Copies the sealed folder `from` to the new folder `to` and compares every
/// byte. It refuses links and an existing `to`, and never changes `from`.
pub fn copy_sealed(from: &Path, to: &Path) -> Result<usize, String> {
    if to.exists() {
        return Err(format!(
            "{} already exists; nothing was copied",
            to.display()
        ));
    }
    let mut files: Vec<PathBuf> = vec![];
    let mut dirs = vec![from.to_path_buf()];
    while let Some(d) = dirs.pop() {
        for e in std::fs::read_dir(&d).map_err(|e| format!("cannot read {}: {e}", d.display()))? {
            let e = e.map_err(|e| e.to_string())?;
            let t = e.file_type().map_err(|e| e.to_string())?;
            if t.is_symlink() {
                return Err(format!(
                    "{} is a link; nothing was copied",
                    e.path().display()
                ));
            } else if t.is_dir() {
                dirs.push(e.path());
            } else {
                files.push(e.path());
            }
        }
    }
    // Built beside `to` and renamed at the end: a stop halfway leaves no half vault.
    let next = to.with_extension("copying");
    let _ = std::fs::remove_dir_all(&next);
    let err = |e: std::io::Error| format!("the copy stopped: {e}; the old folder is unchanged");
    let done = (|| -> std::io::Result<bool> {
        // The folder that holds `to` is paperbeaver's own: nothing at or above it changes.
        let root = to.parent().unwrap_or(to);
        crate::paperwork::vault::private_dir(root, &next).map_err(std::io::Error::other)?;
        for f in &files {
            let dest = next.join(f.strip_prefix(from).map_err(std::io::Error::other)?);
            if let Some(d) = dest.parent() {
                crate::paperwork::vault::private_dir(root, d).map_err(std::io::Error::other)?;
            }
            std::fs::copy(f, &dest)?; // keeps mode 600
            if std::fs::read(f)? != std::fs::read(&dest)? {
                return Ok(false);
            }
        }
        std::fs::rename(&next, to)?;
        Ok(true)
    })();
    match done {
        Ok(true) => Ok(files.len()),
        other => {
            let _ = std::fs::remove_dir_all(&next);
            match other {
                Err(e) => Err(err(e)),
                _ => Err("a copied file differs; the old folder is unchanged".into()),
            }
        }
    }
}

/// True when the data folder also holds the sealed files of `--user` people.
pub fn other_people(data: &Path) -> bool {
    std::fs::read_dir(data.join("users"))
        .into_iter()
        .flatten()
        .flatten()
        .any(|e| e.path().join("paperwork").exists())
}

fn adopt(terminal: bool) -> Said {
    if !terminal {
        return Ok((
            "paperbeaver: only you copy your sealed files, in a terminal; agents and pipes cannot"
                .into(),
            2,
        ));
    }
    let from = paths::data_root()?.join("paperwork");
    let to = paths::own_root().join("paperwork");
    if from == to {
        return Ok((
            "your sealed files are already in this app's own folder".into(),
            0,
        ));
    }
    if other_people(&paths::data_root()?) {
        return Err(
            "other people have sealed files in this data folder too, and adopt copies only yours; nothing was copied"
                .into(),
        );
    }
    if !presence::confirm("copy your sealed paperwork into paperbeaver") {
        return Ok((
            "paperbeaver: macOS did not confirm you; nothing was copied".into(),
            2,
        ));
    }
    let n = copy_sealed(&from, &to)?;
    paths::set_setting("data", "")?;
    Ok((
        format!(
            "copied {n} sealed files to {} and compared each one. paperbeaver uses them now.\nThe old folder is unchanged: {}. Check `bin/paperbeaver list`, then delete it yourself.",
            to.display(),
            from.display()
        ),
        0,
    ))
}

fn dispatch(args: &[String]) -> Said {
    let mut args = args.to_vec();
    let mut user = None;
    if args.first().is_some_and(|a| a == "--user") {
        if args.len() < 2 {
            return Err("--user needs a name".into());
        }
        user = Some(args.remove(1));
        args.remove(0);
    }
    let today = chrono::Local::now().date_naive();
    let word = args.first().map(String::as_str).unwrap_or("help");
    // A report page left behind by anyone's run is removed by the next command.
    for folder in crate::paperwork::vault::paperwork_folders() {
        judge::remove_old_page(folder.parent().unwrap_or(&folder));
    }
    match word {
        "help" | "--help" | "-h" => Ok((HELP.into(), 0)),
        "config" => config(&args[1..]),
        "adopt" => {
            use std::io::IsTerminal;
            adopt(std::io::stdin().is_terminal() && std::io::stdout().is_terminal())
        }
        // bin/paperbeaver opens it; the engine only says the address.
        "listen" => Ok((
            "https://fyodoriv.github.io/paperbeaver/listen.xml\n".into(),
            0,
        )),
        "actions" => {
            let rows: Vec<_> = ACTIONS
                .iter()
                .map(|(name, runs, what)| json!({"name": name, "runs": runs, "what": what, "command": format!("bin/paperbeaver {name}")}))
                .collect();
            Ok((serde_json::to_string_pretty(&rows).unwrap_or_default(), 0))
        }
        // The public facts for the web app (scripts/export-guides.sh). No state is read.
        "guides" => Ok((
            serde_json::to_string_pretty(&facts::processes()).unwrap_or_default(),
            0,
        )),
        "citizenship" => judge::run(&args[1..], &paths::home(user.as_deref())?, today),
        w if ACTIONS.iter().any(|(n, _, _)| *n == w) => {
            let home = paths::home(user.as_deref())?;
            cli::run(&args, &home, today)
        }
        w => Err(format!("no command '{w}'; see bin/paperbeaver help")),
    }
}

/// Runs `paperbeaver ARGS…` and returns the exit code.
pub fn run(args: &[String]) -> i32 {
    match dispatch(args) {
        Ok((out, code)) => {
            if !out.is_empty() {
                println!("{}", out.trim_end_matches('\n'));
            }
            code
        }
        Err(e) => {
            eprintln!("error: {e}");
            2
        }
    }
}
