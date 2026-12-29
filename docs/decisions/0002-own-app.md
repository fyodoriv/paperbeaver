# 2. loonleaf is its own app

- **Status**: accepted
- **Date**: 2026-12-29

## Context

Paperwork and the citizenship test lived inside cashcast, a money assistant. A newcomer should not
need a finance app to study. The paperwork data is the most sensitive we keep and is easier to
guard in a small repo.

## Decision

- Paperwork, the application guide and the exam trainer move to this repo. The CLI is `bin/loonleaf`.
- **Data**: `LOONLEAF_PRIVATE` (tests), else the `data` setting, else `private/`. Sealed files are
  in its `paperwork/` folder.
- **Old files**: `loonleaf adopt` copies them after Touch ID and never deletes the old ones.
- **Key**: copied once from the `cashcast` or `sidequest` Keychain item to `loonleaf`. The old item stays.
- **No server.** The web app is one self-contained HTML file.
- The same file can be a private claude.ai page, so it works on a phone.
- **The page never shows private tracker progress.** It holds public facts and exam progress only.

## Consequences

- The page cannot run actions. It lists them with a copy button.
- Exam progress in the Mac file and on the claude.ai page is separate.
- The vault format keeps its old names, so old files still open.
