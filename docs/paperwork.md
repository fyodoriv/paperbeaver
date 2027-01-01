# The tracker: how to use it

paperbeaver tracks 4 processes on this Mac. Dates, trips and scans are sealed.
Why and how: [threat-model.md](threat-model.md).

Run private commands **in your own Terminal**. They ask for Touch ID or your login password.
An agent or a pipe gets only statuses and yes, no or not certain.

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
Exit 0 means enough. When a saved day is missing or is not a date from 1900 to 2100, it says
that it cannot tell, and names the day. A saved trip or visit that cannot be used (no date, a
year outside 1900 to 2100, or an end before its start) stops the whole count: no total, no sign
day, no police list. It names the row. Remove it with `untrip` or `untemp`, then add it again.
A rule item you marked `na` opens again while a saved value cannot be used. It says which date or row to correct. The mark comes back after.
`--sign` asks for another sign day. Without `--reveal` you get yes, no, or
"not certain": the days are enough only if you came home on a day that two trips share. If you did
not, `untrip` both and add one `trip` for the whole absence. `--json` then has `"met": false` and
`"needs_shared_day": true`.

A `sign_date` you saved between the first day by the official count and the first safe day stays
"not certain", also when you did come home on the shared day. paperbeaver cannot check that. To clear
it, move the sign day to the safe day or later, or remove it.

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
| `collect <kind> <file>` | reads one source. Kinds: `pr-card`, `passport`, `id`, `marital`, `language`, `leases`, `linkedin`, `nomads`, `cra`. A `nomads` collect replaces the saved trips, so give it the whole list. `answers` fails while a row is not read, or while the saved trips (yours too) do not cover a stay the files showed since your last `put` of trips. An early return from a planned end needs no `put`, unless a `put` already answered that plan. A row or planned end clears only when a new stay has every day, country and city it gave; else only a `put` clears it. After a `put`, `answers` warns about shown days and unread rows that no trip covers, and about a stay whose country your trips, or a later file, changed (`police` says it too). One trip is one whole absence, from leaving Canada to coming back. When two saved trips share a day, `answers` warns and names it: the day counts in Canada only if you came home that day. If you did come home, this warning stays, and it does not block `answers`. A trip that ends the day it starts shares no day. A sign day the tool works out counts a shared day as a day abroad. A sign day you `put` stays; if the unshared days are not enough, the warning calls it too early, also when the shared days do not help, and names the first safe day from today on, up to 2100. `answers`, `status`, `show`, `put` and `restore` say this once. `restore` prints these warnings for the older trips. A day still ahead is named once it has passed, also with no new collect. After a `put`, it names no stay that ended before the 5-year window. Before one, a new file that shows such a stay blocks and names it, and a `put` of the same trips clears it. Known limit of one day: while a stay still goes on and a saved trip ends yesterday, today is named from tomorrow. A `restore` marks each reopened stay as read that day, so after its end a shorter row needs a `put`. Every stay a file showed stays counted or named. The tool does not guess why a day is in no trip. So a warning about days that are not real can stay and is safe. It does not block. Examples: an early return from a planned end that a `put` had answered, a plan whose start day moved, a cancelled plan that you left out (it warns after its date), and a one-day trip whose row had no start or end day. Known limit: any `nomads` collect, even of part of the list, ends the block on a draft from an older version, so give it the whole list |
| `collect-all <folder>` | the same for a folder |
| `template --out <file>`, `put <file>` | fill answers by hand; `put` seals them and deletes the file. It warns at once about a value in a day field (such as `from`, `left` or `sign_date`) that is no day from 1900 to 2100. It refuses a field it does not know. If it fails, the file stays, mode 600 |
| `answers` | ready or not (exit 0 = ready); a trip, visit, stay, home or job row that cannot be used is one FAIL that names the row and field. While a trip or visit row cannot be used, or a `nomads` row is not read, no command names a day total or a sign day. A sign day the tool worked out is taken away (one you `put` stays), and so is an empty certificate list; `put` says why, and a `put` of the right rows gives them back, also after a `collect` in between; warns when the document checklist is past its review date. With no usable sign day, `status` and `answers` say that they cannot tell your age, or if your addresses, activities, taxes and passports cover the 5 years |
| `police` | which countries need a police certificate. Trips or stays in one country that touch count as one time away. When the sign day, trips or addresses are missing or unusable, or a row of them has no country or a date that cannot be used, or a `nomads` or lease row is not read or answered, it says that it cannot tell and names each one. It still names the countries it found. It never reads that as none needed |
| `screen <screen.json>` | checks one form screen against your answers; one value per ID number field |
| `show` | the answers, ID numbers and unknown fields hidden. `--reveal` (your own terminal) asks for Touch ID or your login password, then shows them |
| `versions`, `restore <name>` | older drafts. `restore` takes back the answers and keeps the travel record of both drafts, so it names what the older trips miss. It keeps the current record of lease and LinkedIn files ([below](#lease-and-linkedin-rows)). A damaged current draft is kept aside. When the current draft is damaged or gone, the travel record comes from the newest kept version and the file record from all of them: collect nomads, leases and linkedin again |
| `proof <question> <image> --source "<where>"` | keeps a sealed screenshot |
| `report` | asks for Touch ID or your login password, then makes a local evidence page, removed after 10 minutes |

### Lease and LinkedIn rows

Every row of a `leases` or `linkedin` file is saved, or named with the file, the row and the
reason. `answers` fails while a named row is open, and `police` says it is not final while a home
row is open.

- **Each file keeps its own rows.** A collect replaces only the rows of the files it reads. The same
  row in two files is saved once.
- **A file with no readable row changes nothing.** `collect` says so and keeps what it gave before.
- **An open row closes in two ways only:** its own file, with the same name and folder, is read again
  and is fine, or you `put` that list. A renamed or moved file is a new file, so then only `put`
  closes the old rows.
- **Two files that do not agree block.** Two files can give the same home, job or school with
  overlapping days that are not equal. paperbeaver does not choose and does not guess which file is
  newer. It names both rows with their days and what else differs, and `answers` fails until you
  make the files agree and collect the changed file again, or you `put` that list. For a newer
  export, copy the newer file over the old one, then collect it. These do not block: days that do
  not overlap (you moved back), one home that ends the day the next starts, and a row that your
  own `put` list already holds. The one exception: a lease column that is not read and differs
  blocks, also when your list holds the home (see below).
- **One home, written two ways, is one home.** "St", "Rd", "Ave", "Blvd" and "Dr" after a street
  name equal the long word, also before N, S, E, W, NW, NE, SW, SE, Apt, Unit, Suite or a number.
  "Apt" equals "Apartment", "CA" in the country column is Canada, "ON" equals "Ontario" (so for each
  province), and spaces in a postal code do not count. A postal code or a province in one file only
  is the same home, and the row that says more is kept.
- **Anything filled that differs in a column that is read keeps two homes.** That is the street text with its unit number,
  the city, the country, the province or the postal code. Rows with one street, city and country
  whose days overlap then block, as above. Another street, city or country does not block. Two
  rows also stay two when one has only the postal code and the other only the province.
- **Use one file name per source.** A fixed file under a new name is a second file.
- **`collect-all` goes on past what it cannot read.** A broken link, or a folder ending in
  `.csv`, named like a lease or LinkedIn file is named like a row that is not read, and the other
  files are read. For any other kind, such a file fails the command, after every good file was
  read. Any other folder gets a note only: its files are not read. A list such as your trips or
  passports then holds only what the good files gave, so fix the file and run it again.
- **A `put` answers only what was there.** A problem with a whole file, such as no column names,
  stays open again when other content arrives under the same name.
- **A lost or damaged record blocks.** This covers a sealed record that is damaged or gone, and a
  draft file that is damaged or gone while kept versions exist, even if none can be read.
  paperbeaver rebuilds what it can from the versions it can read. A read after the last of them is
  in none. So `answers` fails for both lists. It names the files it knows. It also applies the
  removed-row rule below to each kept version and the next, and to the newest one and your new
  list. A later kept `put` that removed a row answers it. Collect your files again, check each
  list against them, and `put` it. A later
  `restore` to a draft from before the damage does not take that `put` as an answer to it.
- **After a `put` your list wins.** A home, job or school that a file has and your list does not is
  named and blocks until the next `put`.
- **`restore` does not turn a file back.** It takes back your answers, not what the files say.
  Each file keeps its newest known reading. Only the `put`s of the restored draft answer rows. A row
  that a file gives and the restored list lacks is named. A row in the restored list that no file
  gives now is named too. `restore` prints every open row, as `answers` does. So collect again
  after a `restore`. If an older version of paperbeaver wrote a draft, it has no record of its
  files. Its whole list then stays to be checked.
- **A removed row blocks.** This covers homes, jobs and schools. paperbeaver compares the list
  before a write with the list after it:
  1. A row that is in both lists with the same fields is there.
  2. Any other old row is there only if one new row stands for it. A new row is one that the list
     before did not have. It needs the same place: the same address, city and country, or the
     same organization. Each of these that the old row fills must be the same. A job with no
     organization needs the same title too, and study stays study. The new row also covers all
     days of the old row, or has the same first day and gives an end to a row that had none. If
     a day of the old row cannot be read, the new row needs the same first or last day.
  3. Else `answers` fails: these rows are not in your list any more. A row that was already in
     the list never stands in for another. Two rows together do not either.
  - The block ends with a `put`, when the same row is back, or when a later new row stands for
    it. A `put` of one list answers that list only. Or add the row back to its file and collect
    that file again.
  - Two files can give one job with other days. When you then fix the older file, its old row
    is named and blocks, as the row of the other file was there before.
  - A move-out on a row with no end is fine. An end date that you move earlier blocks, also
    when the new end is in the future.
  - An address or a company that you spell another way blocks. "Example Corp." is not
    "Example Corp".
  - Removing a row blocks. One exception: a new or edited row for the same place, in the same
    write, that covers all its days stands for it.
  - It is also no removal when a file still gives the row and your list has the same home and
    days in another spelling.
  - Known limit: a removed current row is not named when the same write adds a new row for the
    same place with the same first day and an end.
  - This also happens when you write a file again under the same name with fewer rows, so write
    the whole list each time. A newer export in a new file removes nothing.
- **File paths stay in the sealed draft.** Messages print the file name only.

| File | Dates it reads | "Still there" |
|---|---|---|
| Lease CSV (`from`, `to`, `country` needed) | whole days: `2024-03-01`, `2024/03/01`, `March 1, 2024`, `1 Mar 2024` | `present` |
| `Positions.csv` | whole days, `Mar 2024`, `2024-03`, `2024` | `present`, or an empty "Finished On" |
| `Education.csv` | the same | `present` |

A row is also named when it has no country (leases), ends before it starts, has too few or too
many cells, has a broken quote or line break, or sits above the line of column names. So is a row
with a year after 2100. So is a row with a filled column under another spelling of a read one, such
as `unit`, `apt`, `suite`, `street`, `town`, `zip`, `state` or `Company`, unless it says the same.
Put a unit number in `address`. One `province` (or `state`) column is read. A lease row is also
named when a comma without quotes moved its cells and left a word as the postal code or a digit in
the country. A comma that moves text into another text column is not found. A file with other column
names, a file that is not UTF-8 text, a PDF, a ZIP or spreadsheet file, or a LinkedIn file with
another name, is named too.

paperbeaver does not guess what another lease column means. Two rules cover them all:

- **One home that differs blocks.** Take two lease rows that are one home with the same days, in one
  file or two. If both fill the same heading with other values, they do not agree. `answers` fails
  until the files agree or you `put` the list. Rent, id and status count too. A renewal has other
  days, so it is not touched. A `put` answers only the values it saw.
- **Unread columns are listed.** `collect` prints, once per file, the headings of all filled columns
  that it does not read. A file with no readable row gets no such note. This note does not block.

The first rule covers only columns that are not read. Read ones are compared as homes, so `St` and
`Street` stay one street. Headings match without case, spaces and signs: `Unit No` is `UnitNo`.
Values match without case and extra spaces. An empty cell, or a heading in one row only, is no
difference. The draft keeps a fingerprint of each unread cell, never its text, and no message
prints it.

Addresses or jobs that an older version collected fail until you check the whole list and `put` it.
It skipped rows without a word, so collecting the files again is not enough.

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
