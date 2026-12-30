# The tracker: how to use it

paperbeaver tracks 4 processes on this Mac. Dates, trips and scans are sealed.
Why and how: [threat-model.md](threat-model.md).

Run private commands **in your own Terminal**. They ask for Touch ID or your login password.
An agent or a pipe gets only statuses and yes/no.

## The processes

| Short name | What |
|---|---|
| `citizenship` | Canadian citizenship (adult) |
| `passport` | first adult passport |
| `ca-after-citizenship` | what to update after becoming a citizen |
| `pr-card` | PR card renewal |

```bash
bin/paperbeaver list
```

```bash
bin/paperbeaver steps passport
```

`list` shows progress and the next step. `steps` is the public checklist.

## 1. Enter your dates and trips (once)

Type each value at the prompt, never after the command.

```bash
bin/paperbeaver set citizenship pr_date
```

```bash
bin/paperbeaver set citizenship birth_date
```

```bash
bin/paperbeaver trip citizenship
```

Run `trip` once per trip outside Canada in the last 5 years. `untrip` removes one.
Time in Canada before PR as a temporary resident: `temp`, and `untemp` to remove it.

## 2. Check your days

```bash
bin/paperbeaver presence citizenship --reveal
```

It shows your days (1,095 needed in the 5 years before you sign) and the earliest sign day.
Exit 0 means enough. `--sign` asks for another sign day. Without `--reveal` you get yes, no, or
"not certain": the days are enough only if you came home on a day that two trips share. If you did
not, `untrip` both and add one `trip` for the whole absence. `--json` then has `"met": false` and
`"needs_shared_day": true`.

## 3. Work through the steps

```bash
bin/paperbeaver show citizenship
```

```bash
bin/paperbeaver mark citizenship taxes done
```

States: `todo`, `done`, `na` (not needed). `--add-note` asks for a sealed note.

Keep a sealed scan, then delete the original:

```bash
bin/paperbeaver attach citizenship passport-pages /path/to/scan.pdf
```

`bin/paperbeaver files citizenship --reveal` lists scans.
`bin/paperbeaver export-file citizenship <id> --out <new file>` gets one back.
`bin/paperbeaver show citizenship --reveal` shows notes and deadlines.

## 4. The guided application

Your agent sees your answers here. Read [privacy.md](privacy.md#the-guided-application) first.

Ask your agent: "help me with my citizenship application"
([skill](../skills/citizenship-application/SKILL.md)). Or run the verbs:

| Verb (`bin/paperbeaver citizenship …`) | Does |
|---|---|
| `status` | each question: done, fix, open, confirm |
| `questions` | every question still open |
| `collect <kind> <file>` | reads one source. Kinds: `pr-card`, `passport`, `id`, `marital`, `language`, `leases`, `linkedin`, `nomads`, `cra`. A `nomads` collect replaces the saved trips, so give it the whole list. `answers` fails while a row is not read, or while the saved trips (yours too) do not cover a stay the files showed since your last `put` of trips. An early return from a planned end needs no `put`, unless a `put` already answered that plan. A row or planned end clears only when a new stay has every day, country and city it gave; else only a `put` clears it. After a `put`, `answers` warns about shown days and unread rows that no trip covers, and about a stay whose country your trips, or a later file, changed (`police` says it too). One trip is one whole absence, from leaving Canada to coming back. When two saved trips share a day, `answers` warns and names it: the day counts in Canada only if you came home that day. If you did come home, this warning stays, and it does not block `answers`. A trip that ends the day it starts shares no day. A sign day the tool works out counts a shared day as a day abroad. A sign day you `put` stays; if it needs a shared day, the warning calls it too early and names the first safe day. `restore` prints these warnings for the older trips. A day still ahead is named once it has passed, also with no new collect. After a `put`, it names no stay that ended before the 5-year window. Before one, a new file that shows such a stay blocks and names it, and a `put` of the same trips clears it. Known limit of one day: while a stay still goes on and a saved trip ends yesterday, today is named from tomorrow. A `restore` marks each reopened stay as read that day, so after its end a shorter row needs a `put`. Every stay a file showed stays counted or named. The tool does not guess why a day is in no trip. So a warning about days that are not real can stay and is safe. It does not block. Examples: an early return from a planned end that a `put` had answered, a plan whose start day moved, a cancelled plan that you left out (it warns after its date), and a one-day trip whose row had no start or end day. Known limit: any `nomads` collect, even of part of the list, ends the block on a draft from an older version, so give it the whole list |
| `collect-all <folder>` | the same for a folder |
| `template --out <file>`, `put <file>` | fill answers by hand; `put` seals them and deletes the file. It refuses a field it does not know. If it fails, the file stays, mode 600 |
| `answers` | ready or not (exit 0 = ready); warns when the document checklist is past its review date |
| `police` | which countries need a police certificate |
| `screen <screen.json>` | checks one form screen against your answers; one value per ID number field |
| `show` | the answers, ID numbers and unknown fields hidden. `--reveal` (your own terminal) asks for Touch ID or your login password, then shows them |
| `versions`, `restore <name>` | older drafts. `restore` takes back the answers and keeps the travel record of both drafts, so it names what the older trips miss. A damaged current draft is kept aside, and its record cannot be read |
| `proof <question> <image> --source "<where>"` | keeps a sealed screenshot |
| `report` | asks for Touch ID or your login password, then makes a local evidence page, removed after 10 minutes |

## Keep it healthy

- `bin/paperbeaver doctor`: expect only `ok` lines.
- `bin/paperbeaver sources`: how old each fact check is.
- `bin/paperbeaver sources --live`: re-reads every official page. `CHANGED` means a rule moved.
  `MANUAL` is a PDF (the file starts with `%PDF`): check its quotes by hand.
  `UNREACHABLE` is a page that could not be read, also after one retry for a short outage. A blank
page, or a web page at a `.pdf` address, was not read. After two pages in a row fail on one site,
the rest of that site's pages are not asked for, and are listed as `UNREACHABLE`.
  Exit code: 1 with any `CHANGED` row. If none, 3 with any `UNREACHABLE` row. Else 0
  (`MANUAL` rows do not fail it).
