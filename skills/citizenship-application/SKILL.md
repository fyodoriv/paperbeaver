---
name: citizenship-application
description: Guides the owner, screen by screen, through the IRCC online application for Canadian citizenship (adults) in Chrome, from one private answers file, with deterministic judges that check the answers before you start and each form screen before Next. Collects most answers from the owner's own sources over several sessions (PR card and passport photos, language result, nomads.com trips, LinkedIn, leases in mail, CRA My Account, marital documents) into a versioned private draft, and says which police certificates are needed. Covers getting ready (answers, documents, police certificates, the day count), the physical presence calculator, every form section, uploads, fee, signing and submitting (the owner does these), and everything after (AOR, changes, test, ceremony, passport). Use when the user says "guide me through my citizenship application", "what goes in this field", "check this screen", "am I ready to apply for citizenship", or "what do you still need from me for citizenship", "collect my citizenship info", "here are my PR card photos", "which police certificates do I need", "continue my citizenship draft", or "show me my citizenship evidence". Don't use to type ID numbers, sign in, pay, sign, attest or submit (the owner does those), for the private Paperwork tracker view (use the paperwork skill), or for other immigration forms.
---

# Citizenship application, guided

Read [privacy](../../docs/privacy.md#the-guided-application) first.

**Say that you see the answers.** Before you collect or check anything, say: "I see your answers
in this chat: names, dates and addresses. The tool hides ID numbers, but I can see them on the form,
in this chat, and in files, photos and screenshots you share." Say it once per session, also when all you do is check one screen.

The owner opens a Claude session in this repo and the IRCC application in Chrome, then asks
you to guide them. You read each screen, say what goes in each field, and run a judge before
they move on. Every rule comes from an official page: `engine/src/paperwork/facts.rs`
(quotes, re-checked live). The judges are `bin/paperbeaver citizenship`
(logic: `engine/src/paperwork/citizenship/answers.rs`, tests: `engine/tests/citizenship.rs`).

## Hard rules

- **The owner acts; you read.** Never sign in, type a password, type an ID number (UCI,
  SIN, passport, PR card), upload a document, pay, tick a declaration, sign or submit. Never
  click Submit, Pay, Sign or Transmit. The owner types every field and clicks Next. If the
  owner asks you to type a plain field (an address, a date, a job title), do it only on that
  screen with their yes, and never an ID number.
- **Private data stays private.** The answers live only in the sealed draft,
  `<data folder>/paperwork/citizenship/answers.sqv`. Read them with `bin/paperbeaver citizenship show`:
  it hides ID numbers, but not names, dates or addresses. `put` refuses a field it does not know.
  Never guess an ID number with `screen`. Never run `show --reveal`: only the owner
  does, in their own terminal. Never open the file another way. Never copy a value into git, a PR,
  an issue, a test, a log, memory, an artifact or a published page. Never repeat an ID number in
  chat: say where it is ("your UCI: answers key `uci`, also next to the photo on your PR card").
- **Screen files are scratch.** Write each screen's JSON under `$TMPDIR`, run the judge,
  then delete it.
- **Read pages as text.** Use `get_page_text` and `read_page` (Claude in Chrome). Prefer them
  to screenshots: a screenshot of the form holds ID numbers.
- **Facts first.** Fees and rules change. At the start of each session run the facts check
  (below); on CHANGED, stop and update the facts before you advise.

## 0. Start of every session

1. Facts: `bin/paperbeaver sources --live` outside the agent sandbox (canada.ca
   resets connections from it). Need 0 CHANGED and 0 UNREACHABLE. MANUAL is a PDF: read it.
   On UNREACHABLE (exit 3), run it once more. Still there: open each page in Chrome and
   compare its quotes. Page gone or blocked: tell the owner that fact is unchecked, and
   find the live official page before you advise on it.
2. Answers: `bin/paperbeaver citizenship answers`. Exit 0 and "ready: yes" means go.
   - ASK lines: the owner's batch. Print them all at once with
     `bin/paperbeaver citizenship questions`, ask the owner for them, write them to a
     scratch TOML file under `$TMPDIR` made mode 600 (`umask 077` first), and run
     `bin/paperbeaver citizenship put <file>`. `put` seals the answers and removes the
     scratch file. If it fails, the file stays, mode 600: fix it and run `put` again,
     or delete it. A section merges key by key (a file with only
     `[taxes]` `cra_consent` keeps the SIN and the years); a list is replaced whole,
     so write every row of a list. It refuses a `.sqv` file or any file in the citizenship
     folder. Then run the judge again. Never ask one question at a time.
   - FAIL lines: explain each in plain words with its fix. A presence FAIL names the earliest
     sign day: the owner moves `sign_date`, or waits.
   - WARN lines: say them; the owner decides.
   - No file yet: `bin/paperbeaver citizenship template --out <file>` writes a blank one, mode 600.
     The `answers` judge FAILs a scratch answers file in `$TMPDIR` that others can read.
3. Documents ready (step "Gather documents" in the facts): colour scans of every passport's
   identity pages, two IDs, the language proof (ages 18 to 54), each police certificate the
   judge asks for, translations with affidavits, name change papers. The owner says yes or
   no to each; nothing is uploaded yet.

## 0.5 Collect the answers (several sessions; the draft)

The answers file is the draft. It grows over days: each collector merges what it finds,
keeps a dated copy first (`versions`, `restore <name>`), and never replaces what the owner
wrote. Start every session with `bin/paperbeaver citizenship status`: one line per
question (done, fix, open, confirm) with its source, and "facts filled: N/20". The IRCC
online form may also save progress; do not rely on it: the file is the source of truth.

For each source the owner gives: read it, write its text to a scratch file under `$TMPDIR`,
run `bin/paperbeaver citizenship collect <kind> <file>`, then delete the scratch file.
The collector prints which keys it added, never a value.

**Use one file name per source** (`leases.csv`, `Positions.csv`), in the same folder each time.
A fixed file under a new name is a second file.
**Write the whole list each time**: a file read again under one name replaces its own rows, so
list every home or job again, not only the new one. `collect` prints the days of each home, job or
school it removes: tell the owner those days. When `answers` says two files do not agree about a
home, job or school, do not choose a day: ask the owner which days are right, fix the source, and
collect that same file again, or have the owner `put` the checked list.

**Hand a section back to the collectors.** A `put` of one key marks its whole section
(`contact`, `taxes`, `name`) as the owner's: later collects only fill its missing keys. `put`
cannot remove one key either. To hand it back, run `bin/paperbeaver citizenship versions` and
`restore` the draft kept before that `put` (the newest one right after the `put`). This also
undoes every later change, so `put` or collect those again. If that `put` was the first write of
the draft, `versions` says "no versions yet" and there is nothing to restore.

`restore` takes back answers, not the travel record: every stay and row the nomads files showed
stays on record, and it prints what the older trips miss. Fix that with a whole-file collect or a
`put` of the whole list.

**Collect again after a `restore`**, every source with its whole file. A row that `restore` or
`answers` calls "in your list and in no file read since" is removed by the next `collect` of that
kind. Before it, add the row back to the file, or have the owner `put` the checked list.

| Source the owner gives | How you read it | Kind |
|---|---|---|
| PR card photos (front and back) | Read the images; copy the front lines with "UCI" and "PR since", and the 3 lines of `<` letters on the back exactly | `pr-card` |
| Passport photo (data page), one file each | the "Date of issue" line and the 2 lines of `<` letters | `passport` |
| Driver's licence or health card photo | only the kind of card (no number) | `id` |
| Language test result or diploma | the file's text | `language` |
| nomads.com travel history | in the owner's Chrome, the trips list (get_page_text) or the profile JSON, or the site's CSV export ("Arrival date", "Departure date", "City", "Country"); `collect` refuses any file with no readable stay and keeps the saved trips, so then write it yourself as CSV `start,end,city,country`. Every row needs two whole days and a country. A row that is not read (open end, "present", a month only) is named, and `answers` fails until the fixed row is read or the owner `put`s the trips. Another stay on the same start day does not clear it: the stay must be new and have every day, country and city the row gave. Never guess an end date. Always collect the whole file: a collect replaces every saved nomads trip | `nomads` |
| LinkedIn | the owner's data export (Positions.csv, Education.csv, Email Addresses.csv, PhoneNumbers.csv; the owner downloads it), or the Experience page written in the Positions.csv columns. A row that is not read is named: fix it from the source, never guess a date (see "Lease and LinkedIn rows" below) | `linkedin` |
| Addresses | the owner's mail in Chrome (search lease, tenancy, utility, moving) and CRA My Account; write CSV `from,to,address,city,country,postal_code` with whole days, `to` = present for now. If a source gives only a month, ask the owner for the day; never guess it. A row that is not read is named, and `answers` fails (see "Lease and LinkedIn rows" below) | `leases` |
| Marital status | a marriage, divorce or separation document | `marital` |
| Previous visitor visit | stays in Canada before the PR date come from nomads.com (`temp_periods`, status visitor); check the status against the visa or permit in the passport or the IRCC account and fix it in the file | `nomads` |
| Taxes | CRA My Account (the owner signs in) > Tax returns, page text | `cra` |

- The magic letters (`<<<`) carry check digits: "fails its check digits" means a letter is
  misread; zoom in and read it again.
- A folder with every scratch file: `collect-all <dir>` (file names say the kind).
- Run `pr-card` before `nomads`: time before PR needs the PR date. `police` also waits for
  it: it prints "cannot tell if a police certificate is needed" and names what is missing.
- **"cannot tell" is not "no".** `police`, `answers`, `status`, `show` and the evidence page say
  it when a day or list is missing or unusable. Get that value; never tell the owner that no
  certificate is needed or that the days are enough.
  `police` can name countries and also say "cannot tell". Say both: ask for those certificates
  now, and fix the named row, which can add more.
  A FAIL such as "`trips` row 1: `left` is not a date" means there is no day total and no sign
  day until that row is right. Do not work one out from the other rows. Fix the row with `put`.
- nomads.com: click "Expand all N trips" first. Page text and script results are cut near
  1,000 characters, so build the CSV in the page from the table cells' text and read it in
  slices of about 20 rows. Read cell text only: a result that holds link attributes is blocked.
- Lease mail often has no unit number or postal code. Collect what a message confirms and put
  the missing parts in the owner's batch. Open only the kinds of mail the owner agreed to
  (never delivery receipts for an address without a yes).
- Derived on each collect: the sign day (first day with 1,095 days), the city, the contact
  address, other names (a passport in another name), the tax years you had to file,
  and `police_certificates: []` when none is needed.
- Police certificates: `bin/paperbeaver citizenship police` names each country with
  183+ days in a row in the last 4 years (each country of a multi-country trip counts on its
  own). Tell the owner to ask early: they take weeks to months.
- What stays with the owner: the choices (`confirm` rows: say the usual answer, they say
  yes or change it), `prohibitions_none`, the two consents, `taxes.cra_consent`, and any ID
  number a source masks (CRA shows part of the SIN). Ask them all in one batch.
- Scratch files hold ID numbers: delete each right after its collect.

### Check the trips against outside records (before the sign day is final)

The nomads.com list is the owner's own log. Do not trust its border days. Check each trip
since the PR date, because each wrong day moves the count by 1.

- **The list gives arrival days, not leave days.** An evening flight leaves Canada the day
  before the first stay starts. Read the ticket mail for the departure day.
- **A flight home due near midnight may land the next day.** The return day is the day the
  owner crossed the border. Best mail evidence: the CBSA declaration mail (ArriveCAN, sent
  minutes before the kiosk) and a ride receipt from the airport with its pickup time. A
  declaration mail sent 1 to 3 days before the flight is an advance declaration, not a crossing.
- **A row that is not read blocks ready.** `collect` names it by row number. Ask the owner for
  the missing day, fix that row **in the whole file** and collect the whole file again. A collect
  replaces every saved nomads trip. A scratch file is deleted after its collect, so build the
  whole list again. Deleting the row does not clear it. It clears when a stay not read before,
  with every day, country and city the row gave, is read, or when the owner `put`s the trips. A
  row with no day, or with broken quotes, clears only with `put`. A stay that was already read
  beside the bad row does not clear it either: the owner checks and `put`s.
- **Every stay a file showed stays counted or named.** Before any `put`, a later file can shorten
  a planned end by itself (see "A trip still going on"). `answers` fails while the saved trips do
  not cover a stay shown since the last `put` of trips. That includes trips the owner `put`: a
  collect never changes them, so check the named stay, add it if it is real, and `put` again.
  The same file collected after that `put` does not block again.
- **A `put` of part of the list warns.** `put` and `answers` name the days of each shown stay
  that no trip covers, and each row not read that the `put` answered and no trip covers. A
  border day at each end may differ. A day where two shown stays meet is checked too.
  `restore` prints these warnings for the older trips. Read them to the owner. If one is real, `put` the whole list. A day still ahead is named once
  it has passed. A stay that ended before the 5-year window is not named. A row's warning goes
  when a trip covers the days it gave, in its country.
- **Some warnings can stay, and are safe when the days are not real.** The tool does not guess
  why a day is in no trip, and these warnings do not block. Say so to the owner:
  - an early return from a planned end that a `put` had answered;
  - a typo since fixed in the tracker, or an end day the file still had after the return;
  - a plan whose start day moved, so the days before the real start stay named;
  - a plan that was cancelled and left out of the `put`: it warns once its date has passed;
  - a row with no day, or one an older version answered;
  - a row not read from before the 5-year window, or a one-day trip whose row had no start day
    or no end day.
- **A trip in another country than the files showed warns** (in `put`, `answers`, `police`, `status` and the evidence page). A `put` can change a stay's
  country, and so can a later file. `answers` and `police` name it. Police certificates follow
  the trips. Ask the owner which country is right, then `put` it. If a file was wrong, the
  warning can stay.
- **A day that two saved trips share warns.** It counts as a day in Canada only if the owner
  came home that day and left again. Ask the owner. If they did not, `put` one trip for the
  whole absence. A true homecoming keeps this warning; it does not block. A trip that ends the
  day it starts shares no day. A sign day that the tool works out counts these days as days
  abroad. A sign day you `put` stays, and the warning says how many of its days are shared days.
  If it needs them, or is short even with them, the warning calls the day too early and names the
  first safe day from that day, or from today, on. It is said once: inside the `presence` FAIL
  when that check fails. A `put` of trips, `sign_date`, `pr_date` or `temp_periods` prints it.
- **Lease and LinkedIn rows stay with their file.** A collect replaces only the rows of the files
  it reads. An open row closes in two ways only: its own file (same name and folder) is read again
  and is fine, or the owner `put`s that list. A renamed or moved file is a new file, so then only
  `put` closes the old rows. A file with no readable row keeps what it gave before. After a `put`,
  a home, job or school that a file has and the list does not is named and blocks until the next
  `put`: read it to the owner.
- **Addresses or jobs from an older version** block until the owner checks the whole list and
  `put`s it. Collecting the files again is not enough.
- **A draft from an older version is not ready.** `answers` fails on nomads trips it read. Collect
  the whole file again, or check every trip and `put`. Every saved answer stays.
  A collect of only part of the list also ends this block, so always give the whole file.
- **A trip still going on** has no return day yet. Write the sign day as its end day, and correct
  it when the owner is back. `answers` warns while a trip ends after today. An earlier end then
  needs no `put`. An end that was already past when collected, and now is shorter, does. If a
  `put` already answered the plan, the days after the return stay named as a warning.
  After the planned day passes, `answers` warns until a newer file or a corrected end. A trip
  `put` before its return day warns after that day until the trips are `put` again.
- **These rows only warn:** a stay in Canada with a full start day but no usable end (only the
  start day is used), and a row the owner already answered with `put`.
- **A short gap between two stays abroad is read as travel.** With no listed stay in Canada,
  the collector joins stays up to 2 days apart into one trip (this can only lower the count).
  If the owner did come back to Canada then, split the trip with `put`.
- **`answers` warns that trips come from the nomads list only** until `put` sets `trips`.
  Put the checked rows (the whole list), never only to silence the warning. **One trip is one
  whole absence,** from leaving Canada to coming back. Tracker rows that touch become one
  trip.
- **Rate each leave day and return day** high, medium or low, and give the reason. High
  needs 2 sources that do not come from each other, one a record of that day. A return day
  also needs a record on the Canadian side. The owner's calendar is a plan, never enough alone.
  Apply the same rule to every row: a leave day needs a record in Canada on that day or the
  day before, and a row that rests on an open question is medium until the answer.
- **Read every ride and food-delivery receipt on each border day, from every provider**
  (every ride and delivery app they use), not only receipts with an airport charge. A ride to the
  airport proves the leave day; a ride from it proves the return day. List the provider's
  mails for the whole period first to see which providers the owner uses.
- **List every stretch of 6 days or more with no located photo**, from the photo index, and
  check each one for receipts. Name the ones with no record as weak stretches, with their cost.
- **Sweep every month since the PR date** for a trip the list does not hold: photo places,
  declaration mails, airport ride receipts, booking mails, carrier mails. Say what you searched
  and what you did not. "None found" is not "none exist": ask the owner to confirm.
- **Photos prove where a phone was, not who held it.** A library can hold photos from other
  people's phones. Name the phone model when a photo is the proof.
- **Never write "ready to submit" while a question is open.** Put each row below high, each
  airport ride with no flight, and same-day border trips in a loud gaps list,
  each with one question the owner can answer in a word, and the official fix: the CBSA
  travel history request and the US I-94 travel history page (the owner types the passport
  details).

### The evidence page (the owner's one view of the draft)

After each collect, keep a screenshot of the source as proof, then rebuild the page:

1. Proof from a photo the owner gave (PR card, passport, licence, language result,
   marital documents): `bin/paperbeaver citizenship proof <question> <photo>
   --source "PR card, back"`. One photo can back several questions (run `proof` per question).
2. Proof from a web page (nomads.com, LinkedIn, CRA, a lease email): scroll the part that
   holds the answer into view in the owner's Chrome, take a Claude in Chrome screenshot saved
   to disk at full scale, then `proof <question> <saved path> --source "<page, part>"
   --url <page URL>`. Then delete the saved copy (it is outside the sandbox: run `rm` with the
   sandbox off).
3. `bin/paperbeaver citizenship report` writes `<data folder>/paperwork/citizenship/evidence.html`
   (mode 600): every question with its answer, source, the day it was collected and its
   screenshots, the police certificates and what is next. It prints only the path and counts.
   macOS first asks the owner for Touch ID or the login password: say so before you run it, and
   run it outside the agent sandbox. On "did not confirm you" (exit 2), stop and ask the owner;
   never retry on your own.
   Tell the owner to open it on this Mac within 10 minutes: then it is removed (run `report`
   again). The screenshots stay sealed in `proofs/` (`<name>.sqv`). Never read, publish, upload or send the page: it
   holds every private value.

## 1. Sign in (owner)

Open the official sign-in page (`https://citapply-citdemande.apps.cic.gc.ca/en/landing`) in a
Chrome tab. The owner signs in. Wait; do not touch the sign-in page.

## 2. The screen loop (every screen until the review page)

1. `get_page_text` and `read_page` (interactive) on the IRCC tab. Name the screen.
2. For each field, say what goes in it, from the answers file and the section guide below.
   ID numbers: say which key and document hold it, never the number.
3. The owner types and says "done".
4. `read_page` again. Write `{"screen": "<name>", "fields": [{"label": "...", "value": "..."}]}`
   with every field's label and current value to `$TMPDIR/screen.json`, then run
   `bin/paperbeaver citizenship screen $TMPDIR/screen.json` and delete the file.
   - Exit 0: every known field MATCHes; tell the owner to click Next (or Save).
   - MISMATCH or EMPTY: name the field; the owner fixes it; repeat from 4.
   - UNKNOWN: no rule for that label; check it by hand against the section guide.
   - Tables (other names, past addresses, trips, jobs) come back UNKNOWN on purpose: compare
     each row by hand with the same list in the answers file.
5. If a screen asks something the answers file does not hold, add the question to the
   batch, and help the owner add the answer to the file, then judge again.

## 3. Section guide (the online form asks the CIT 0002 questions)

| Section | What to enter | Traps |
|---|---|---|
| Service language, accommodation (Q1-2) | `service_language`; `accommodation` | none means none |
| Personal details (Q3-6) | `uci` (8 or 10 digits), `name` exactly as on the PR card or Confirmation of PR, `other_names`, `marital_status` | no given name: leave it empty, never "NA" or "*"; a name change since PR needs documents |
| Contact (Q7) | `contact` | street words in full (Street, not St); phone with country code; the email gets the e-certificate |
| Representative (Q8) | `representative` | yes means IMM 5476; a representative who submits for you means paper |
| Physical presence (Q9) | the calculator in the account | see step 4 below; the calculator's application date is the sign day |
| Address history (Q10) | `addresses`, newest first, current address first | covers all 5 years, no gaps, postal codes; row 1 copies the contact address |
| Work and study (Q11) | `activities` | every month of 5 years: work, school, language classes, unemployed, caregiver; "present" for ongoing; leave "Province or state" empty unless the country is Canada or the United States (the sign step refuses it) |
| Taxes (Q12) | `taxes.sin`, each year's had-to-file and filed, `taxes.cra_consent` | the years fill in from the window; answer all 5 even if abroad |
| Status elsewhere (Q13) | `other_status` | your country of citizenship counts |
| Passports (Q14) | `passports` | every one held in the 5 years, numbers exactly, no spaces |
| Language (Q15) | `language_proof` | ages 18 to 54 only; CLB/NCLC 4 |
| Prohibitions (Q16) | `prohibitions_none` | the owner reads and ticks each; unsure means a lawyer first |
| Certificate (Q17) | `certificate` | electronic needs the email |
| MP, Elections Canada (Q18) | `consent_mp`, `consent_electors` | either answer is fine |
| Sign (Q19) | `city`, `sign_date` | the sign day must equal the calculator's application date |

## 4. Physical presence calculator (in the account)

The online application must use the calculator in the account. Enter `pr_date`, each
`temp_periods` entry (half days, up to 365), and each `trips` entry (left, returned,
country). The day you leave and the day you return count as days in Canada. Compare the
calculator's total with the judge's presence line (`answers` prints "N days in Canada"):
they must be the same. If they differ, find the trip that differs before you go on.

## 5. Uploads, fee, sign, submit (owner)

1. Uploads: the owner uploads each scan from step 0.3. Read the upload list on the page and
   tick off each document against the judge's findings (police certificates, language proof)
   and against the official
   [document checklist, CIT 0007](https://www.canada.ca/en/immigration-refugees-citizenship/services/application/application-forms-guides/cit0007.html)
   (version 10-2026, checked 2026-12-29). CIT 0007 is the paper form; if the online list
   asks for more, the online list wins. Three rules are easy to miss:
   - Colour copies of the identity pages of **every** passport or travel document that covers
     the 5-year period (name, photo, date and place of birth, number, issue and expiry date),
     plus any validity extension stamp page. No passport for part of it: explain in question 14.
   - Two personal ID documents with name, photo and date of birth. Copy **both sides** when
     both hold information. The passport biographical page can be one of the two.
   - The application date in the physical presence calculation is the same as on the form.

   The other items: CIT 0002 (the application), the physical presence calculation, language
   proof (ages 18 to 54), two photos and the fee receipt (needed online too). The checklist
   itself goes in on paper only. If they apply: IMM 5476, police certificates,
   Indian Act registration proof, name change documents, IRM 0003 (date of birth correction),
   IRM 0002 (gender identifier), CIT 0177 (residence outside Canada), translations,
   guardianship documents, and waivers (CIT 0116, CIT 0547).
2. Fee: the owner pays on the official page when ready to submit. The amount is the
   `pay-fee` item in the facts (`bin/paperbeaver show citizenship`); the facts check
   at the start confirmed it. Then the owner uploads the receipt.
3. Final gate, all fresh: `sources --live` 0 CHANGED and 0 UNREACHABLE (no signing until
   then); `citizenship
   answers` exit 0 with today's date; every screen judged; every upload ticked off; today is
   the sign day in the answers and the calculator.
   "This page is ready" is not the sign check: the sign step runs more rules. Before the
   owner pays, read every work row: a row for a country other than Canada or the United
   States must show no province after its city. If one does, ask the owner, then open the
   row with Edit and press "Save activity" (the field is greyed out and saves empty). If
   signing fails with "Something went wrong with your signature", look for such a rule
   first; no sign request was sent.
   Final ID check, when the owner asks for it: compare each ID number on the form with the
   picture of its document, from two screenshots side by side. Never type or print the
   number: report its length, its last 2 characters, and "match" or "differs". UCI: the
   "ID No" on the PR card front. Passport number: the printed number and the `<<<` line
   (recompute its check digit). Tax number: the Service Canada "SIN Confirmation" letter;
   with no letter, say "checksum passes, yours to confirm", not "match". In the site's file
   viewer a page can hold several viewers: show them all and read the one with a canvas.
   After a long gap, list the browser tabs again before the first read: a tab id can go stale.
   Give each page and each file its own read time, taken from the clock.
4. The owner signs (the date sets the 5-year window), reads the declaration and submits.
   They save the confirmation.

## 6. After submit

Walk the "After you apply" step in the facts (`show citizenship`):
- Confirmation email first; it is not the AOR. The AOR brings the application number. Watch
  spam for mail from an address ending in @cic.gc.ca. Incomplete: fix, recalculate the
  days, sign again, send again.
- While waiting: keep PR status; answer IRCC within the time it gives (usually 30 days); tell
  IRCC about a move, a new email or phone, a trip over 2 weeks, or a criminal charge.
- Fingerprints only if asked: police service, RCMP or an accredited company, never Service
  Canada.
- Test (ages 18 to 54): 30 days from the invitation, 3 tries, 15 of 20 to pass. Use the
  `citizenship-test` skill.
- Ceremony: bring what the invitation lists, and the PR card. IRCC collects the PR card there.
  Lost or stolen card: tell IRCC before the day. Keep the Confirmation of PR.
- After: check the certificate; apply for a passport before any trip abroad.

Mark progress in the private tracker with `bin/paperbeaver mark ca-citizenship-adult
<item> done` (the paperwork skill).
