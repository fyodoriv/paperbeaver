# 2. paperbeaver is its own app

- **Status**: accepted
- **Date**: 2026-12-29

## Context

Paperwork and the citizenship test lived inside cashcast, a money assistant. A newcomer should not
need a finance app to study. The paperwork data is the most sensitive we keep and is easier to
guard in a small repo.

## Decision

- Paperwork, the application guide and the exam trainer move to this repo. The CLI is `bin/paperbeaver`.
- **Data**: `PAPERBEAVER_PRIVATE` (tests), else the `data` setting, else `private/`. Sealed files are
  in its `paperwork/` folder.
- **Old files**: `paperbeaver adopt` copies them after Touch ID and never deletes the old ones.
- **Key**: copied once from the `loonleaf`, `cashcast` or `sidequest` Keychain item to `paperbeaver`. The old item stays.
- **No server.** The web app is one self-contained HTML file.
- **The page never shows private tracker progress.** It holds public facts and exam progress only.

## Consequences

- The page cannot run actions. It lists them with a copy button.
- [0005](0005-one-web-page.md) adds paperwork ticks to the page.
- The vault format keeps its old names, so old files still open.
