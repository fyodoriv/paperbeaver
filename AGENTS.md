# AGENTS.md — paperbeaver guide for agents

## Start here

paperbeaver is a local-first helper for Canadian paperwork:

- a web page with citizenship test practice and paperwork checklists (`web/`, one HTML file, no server)
- a sealed tracker for 4 processes (`engine/`, `bin/paperbeaver list`)
- a guided citizenship application (`bin/paperbeaver citizenship <verb>`)

The canonical branch is `main`. `CLAUDE.md` points to this file.
Read this file, then only the doc the routing table names. Docs map: [`docs/README.md`](docs/README.md).
Before you propose a feature, read [`docs/VISION.md`](docs/VISION.md).

To start the app for a person, follow [`commands/paperbeaver.md`](commands/paperbeaver.md).

## Commands

Run from the repo root.

| Task | Command |
|---|---|
| Setup (safe to repeat) | `scripts/setup.sh` |
| Health check | `scripts/doctor.sh` |
| Build engine and page | `bin/paperbeaver build` |
| One engine test | `cargo test --manifest-path engine/Cargo.toml test_name` |
| Web tests | `(cd web && pnpm test)` |
| Lint | `cargo clippy --manifest-path engine/Cargo.toml --all-targets -- -D warnings && (cd web && pnpm lint)` |
| Fast gate (each commit) | `scripts/check.sh fast` |
| Full gate (before you say done) | `scripts/check.sh` (`NO_CACHE=1` reruns all) |
| E2E only | `scripts/e2e.sh` |
| Checkup | `scripts/checkup.sh` (writes `.metrics/checkup.html`) |
| Speed report | `scripts/metrics.sh` |

## Where to change what

| I want to… | Change | Update too |
|---|---|---|
| Add or fix a question | `web/src/exam/questions/*.json`, then `node scripts/check-guide.mjs` | none |
| Change a view | `web/src/` | `docs/user-stories.md`, `README.md` if users see it |
| Change a process fact | `engine/processes/*.json` or `engine/src/paperwork/facts.rs`, then `scripts/export-guides.sh` | `docs/paperwork.md` |
| Add a process | a JSON file, listed in `engine/src/processes.rs` | `knowledge/README.md` |
| Change the podcast | `web/src/exam/audio.json`, then `node scripts/make-feed.mjs --live`; pictures: `web/art/make-art.mjs` | `skills/listen/SKILL.md` |
| Add an action | `engine/src/app.rs`, then `scripts/export-guides.sh` | `docs/paperwork.md` |
| Change what is private or sealed | `engine/src/paperwork/` | `docs/threat-model.md`, `docs/privacy.md` |
| Change agent behavior | `skills/`, `prompts/`, `commands/` | a case in `evals/cases/`, answers in `evals/selftest.json` |
| Record a hard-to-undo decision | `docs/decisions/NNNN-*.md` | none |
| Track work | [GitHub issues](https://github.com/fyodoriv/paperbeaver/issues) | none |
| Report a problem or idea | [`CONTRIBUTING.md`](CONTRIBUTING.md#report-problems-and-ideas): ask before posting | none |

## Rules

1. **Privacy first.** Never open, search, print or copy anything in `private/paperwork/`, any `.sqv`
   file, or an evidence page. Learn about data only from `bin/paperbeaver` output.
2. Never run `--reveal`, `set`, `trip`, `attach`, `export-file` or `adopt`. They are the owner's.
   Never fake a terminal to get around that.
3. Never type an ID number. Never sign in, pay, sign or submit.
4. Tests and evals use synthetic data, a temp `PAPERBEAVER_PRIVATE` and a temp `PAPERBEAVER_SETTINGS`.
5. No personal fact goes into code, docs, commits, issues or memory.
6. Facts come from official pages, with a quote and a check date.
7. The page stays one file, and never a claude.ai artifact. It sends only the three anonymous counts of
   [decision 0006](docs/decisions/0006-three-anonymous-counts.md): never a new field or address without a new decision. Agents get only redacted tracker output.
8. A bug fix starts with a failing test.
9. Run `scripts/check.sh` before you say done. Show its output.
10. Each change updates its docs in the same commit.
11. A new skill or behavior gets a case in `evals/cases/`.
12. paperbeaver calls no model ([`config/models.yaml`](config/models.yaml)). A new call needs a decision doc.
    Only the evals call one, by hand ([decision 0007](docs/decisions/0007-evals-call-a-model.md)).

## Gotchas

| Date | Symptom | Fix |
|---|---|---|
| 2026-11-22 | `canada.ca` resets the live fact check | Send no custom User-Agent; run `sources --live` outside an agent sandbox |
| 2026-12-29 | `ERR_PNPM_BAD_PM_VERSION` in setup | Run pnpm from inside `web/`, not with `-C`; never `corepack enable` in setup |
| 2026-12-29 | `citizenship show` prints names, dates and addresses | Only ID numbers are hidden. See `docs/privacy.md` |
| 2026-12-30 | safaridriver touch actions on the iOS Simulator never lift the finger, so no click comes | End each tap with `DELETE /actions`, and give each wait a time limit |
| 2026-12-30 | The engine tests pass the 20-minute limit of the hosted Linux job | A slow random test runs alone: add its name to the list in `scripts/engine-tests.sh` |

## Delivery

1. Branch `type/short-description` from `main`.
2. Write Hypothesis, Measurement, Success, Pivot and Anchor in the issue before the code.
3. Change code, tests and docs together. `scripts/check.sh fast` per commit, `scripts/check.sh` before merge.
4. Conventional commit header (`feat:`, `fix:`, `docs:`, `chore:`).
5. PR with `## Summary`, `## Details`, `## Docs`, and Predicted / Observed / Lesson. Add the row to
   `docs/learnings.md`. Merge when the gate is green.

## Docs upkeep

- A behavior change updates its doc in the same PR. The routing table names the doc.
- A trap that cost time gets a dated row in Gotchas, or becomes a test.
- A new `docs/*.md` file gets a row in [`docs/README.md`](docs/README.md).
