//! Paperwork beyond citizenship: each process is one JSON file of public facts
//! in `engine/processes/`, built into the binary. Every item cites an official
//! page and a quote; `paperbeaver sources --live` re-reads them all.

use serde::Deserialize;
use std::sync::OnceLock;

use crate::paperwork::facts::{Item, Process, Rules, Source, Step};

const FILES: &[&str] = &[
    include_str!("../processes/ca-passport-adult.json"),
    include_str!("../processes/ca-after-citizenship.json"),
    include_str!("../processes/ca-pr-card-renewal.json"),
];

#[derive(Deserialize)]
struct RawSource {
    url: String,
    title: String,
    quote: String,
}
#[derive(Deserialize)]
struct RawItem {
    id: String,
    title: String,
    how: String,
    owner_only: bool,
    #[serde(rename = "if")]
    only_if: Option<String>,
    sources: Vec<RawSource>,
}
#[derive(Deserialize)]
struct RawStep {
    id: String,
    title: String,
    items: Vec<RawItem>,
}
#[derive(Deserialize)]
struct RawProcess {
    id: String,
    title: String,
    #[serde(default)]
    aliases: Vec<String>,
    checked: String,
    steps: Vec<RawStep>,
}

/// Process scope: the files are parsed once and their text lives as long as the program.
fn keep(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

type Named = (Process, Vec<&'static str>);

fn item(i: RawItem, checked: &'static str) -> Item {
    Item {
        id: keep(i.id),
        title: keep(i.title),
        how: keep(match &i.only_if {
            Some(c) => format!("Applies: {}. {}", c.trim_end_matches('.'), i.how),
            None => i.how,
        }),
        kind: if i.owner_only { "owner" } else { "check" },
        owner_only: i.owner_only,
        when: i.only_if.is_some().then_some("if-applicable"),
        auto: None,
        sources: i
            .sources
            .into_iter()
            .map(|s| Source {
                url: keep(s.url),
                title: keep(s.title),
                quote: keep(s.quote),
                checked,
            })
            .collect(),
    }
}

fn build(raw: RawProcess) -> Named {
    let checked = keep(raw.checked);
    let title = keep(raw.title);
    let steps = raw
        .steps
        .into_iter()
        .map(|s| Step {
            id: keep(s.id),
            title: keep(s.title),
            items: s.items.into_iter().map(|i| item(i, checked)).collect(),
        })
        .collect();
    let p = Process {
        id: keep(raw.id),
        title,
        summary: title,
        rules: Rules::none(),
        steps,
    };
    (p, raw.aliases.into_iter().map(keep).collect())
}

fn all() -> &'static [Named] {
    static ALL: OnceLock<Vec<Named>> = OnceLock::new();
    ALL.get_or_init(|| {
        FILES
            .iter()
            .map(|f| build(serde_json::from_str(f).expect("a process file in engine/processes")))
            .collect()
    })
}

pub fn processes() -> Vec<Process> {
    all().iter().map(|(p, _)| p.clone()).collect()
}

/// The id a short name stands for, such as "passport".
pub fn alias(word: &str) -> Option<&'static str> {
    all()
        .iter()
        .find(|(_, names)| names.contains(&word))
        .map(|(p, _)| p.id)
}
