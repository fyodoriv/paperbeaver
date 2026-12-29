# 4. Name, scope, dates, and facts newer than the guide

- **Status**: accepted
- **Date**: 2026-12-29

## Context

The owner asked for one app for all kinds of paperwork, with a unique name that fits Canada, and
for the best citizenship exam app. The official guide is from 2012. Some of its facts are old, and
it names no current office holder.

## Decision

- **Name**: loonleaf = loon + loose-leaf paper + maple leaf. It was free on npm, crates.io and GitHub.
- **Scope**: any government paperwork of a person in Canada. Each process is one JSON file or one
  Rust module. It starts with citizenship, the passport, changes after citizenship, and the PR card.
- **The owner's dates** live in three private places, never in this repo: the sealed tracker, the
  owner's reminders app, and the exam page's own saved plan.
- **Questions** quote the official guide.
- **Exception**: a fact newer than the guide quotes its own official page. This covers the office
  holders and each "Changed since the guide" note. The learner sees the day it was checked.
- `scripts/check-guide.mjs` reads those pages again after 7 days. An office holder checked more
  than 90 days ago fails. With no network and no saved page, the check fails.

## Consequences

- The gate needs the network once a week.
- A new office holder turns the gate red until someone updates the question. That is wanted.
