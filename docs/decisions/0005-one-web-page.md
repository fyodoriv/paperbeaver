# 5. One web page for practice and paperwork, for everyone

- **Status**: accepted
- **Date**: 2026-12-29

## Context

The app was made for one person. Other people want to train too, and most have no agent and no
developer tools. A private claude.ai page gave phone access, but only to one person.

## Decision

- **No hosted agent page.** The built HTML file is the only page. It is the same file on a Mac, as a
  website (GitHub Pages) and as an attachment. The website adds only an icon, a share picture and a
  manifest, so a phone can keep it on the home screen.
- **Paperwork checklists can be ticked in the page.** Ticks hold a step id and a time, nothing typed.
  The sealed Mac tracker stays the place for dates, trips and scans. The two never mix.
- **Progress moves by file.** There is no account and no server. Two sides merge; the newest answer wins.
- **Place is one choice.** It filters questions about local office holders: Toronto, or a province or
  territory. With no choice, a learner gets only the questions about all of Canada. (It was a choice of
  three until 2026-12-29.)
- **License**: PolyForm Noncommercial 1.0.0, the same as the owner's other public app.

## Consequences

- Progress does not sync by itself.
- Each place needs its own office questions, each with an official page and a proof. A place whose sites
  refuse automated reads gets links instead (today: Prince Edward Island and Yukon).
- The website is deployed by `.github/workflows/ci.yml` after a green gate, only while the repo is public.
