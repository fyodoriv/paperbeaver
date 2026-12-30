---
name: paperwork
description: Walks the owner through a Canadian paperwork process with paperbeaver's sealed tracker - citizenship, first passport, after citizenship, PR card renewal. Use for "what's left for citizenship", "renew my PR card", "how do I get my first passport", "do I have enough days in Canada", "are the rules still current" or to add a government process. Don't use to fill official forms (citizenship-application), sign in, pay or submit, or to read the owner's documents.
---

# Paperwork, privately

Read [the threat model](../../docs/threat-model.md) before you change anything here.

## Hard rules

- Use only the redacted view: `bin/paperbeaver list`, `steps`, `show`, `presence`, `files`, `doctor`,
  `sources`. It gives statuses, counts and public text, never dates, notes or file names.
- Never run `--reveal`, `set`, `trip`, `untrip`, `temp`, `untemp`, `attach`, `export-file` or
  `adopt`, and never open a `.sqv` file. Never fake a terminal.
- Never read the owner's terminal, and never copy the data folder anywhere.
- Never type ID numbers, sign in, pay, sign or submit. Show the step's text and official source.
- If the owner pastes a date or ID number in chat, do not repeat or save it.

## Steps

1. `bin/paperbeaver show <process>` (`citizenship`, `passport`, `pr-card`, `ca-after-citizenship`).
   Give the next action and the first open items, each with its source.
2. Private values: give the owner the command to run in their own Terminal, for example
   `bin/paperbeaver set citizenship pr_date` or `bin/paperbeaver trip citizenship`. They type at the prompt.
3. When they say an item is done or not needed: `bin/paperbeaver mark <process> <item> done` (or `na`).
   `na` is refused where the rule applies to them: say so and keep it.
4. `bin/paperbeaver presence <process>` answers yes, no, or not certain (two trips share a day; say
   what it prints, and do not call that a yes). Counts show only to the owner with `--reveal`.
5. Items marked `[only you]`: give the instructions word for word and stop.

## Keep the facts current

1. Before advice on a fee, day count or document: `bin/paperbeaver sources --live`, outside the agent
   sandbox (canada.ca resets sandbox connections). MANUAL is a PDF: check the quotes by hand.
2. On CHANGED, read the page, then update the quote, rule and check date in
   `engine/processes/*.json` or `engine/src/paperwork/facts.rs`. Run the engine tests and
   `scripts/export-guides.sh`.
3. On UNREACHABLE (exit 3), run it once more. Still there: open the page in a browser and compare
   its quotes. If you cannot read it, say that fact is unchecked. Before anything is signed or
   paid, need 0 CHANGED and 0 UNREACHABLE.

## Add a process

Add `engine/processes/<id>.json`, list it in `engine/src/processes.rs`, cite official pages with a
quote and date, run `node scripts/check-processes.mjs --live` and `scripts/export-guides.sh`.
