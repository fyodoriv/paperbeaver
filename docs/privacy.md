# Privacy

- **The web page** saves what you do only in your browser's local storage, on your device. It never
  sends your answers, dates or ticks.
- **The website counts three things**, with no name and no ID, and you can turn it off
  ([what is counted](#what-the-website-counts)).
- **The Mac app** (optional) saves application details in encrypted files on your own Mac. They never
  go into the web page.

There is no account, no cookie and no server that holds your data. Personal data stays out of git. Details and limits: [threat-model.md](threat-model.md).

## Where data lives

| Data | Location | Leaves the computer? |
|---|---|---|
| Code, questions, official facts | the repo | yes, it holds no personal data |
| Tracker: dates, trips, notes, scans, progress marks | `private/paperwork/`, encrypted | no |
| Application answers and proofs | `private/paperwork/citizenship/`, encrypted | to your agent, if you use the guide |
| Encryption key | macOS Keychain, service `paperbeaver`, account `paperwork-key` | no |
| Exam progress, including guesses marked for review, and paperwork ticks | your browser's local storage | only when you copy a session or save a file |
| Agent preferences (optional) | `private/profile/`, `private/memory/`, plain text | your agent reads them |

The data folder is, in this order: `PAPERBEAVER_PRIVATE` (tests), the `data` setting, `private/`.

## Progress on the web page

- **What it is**: per question, how often you were right or wrong and when it returns; mock test
  scores and times; test-day and paperwork ticks; your two plan dates; the province or territory you chose (or Toronto).
- **Where**: in this browser (`localStorage`). A running test is kept there too, so a refresh keeps it.
  So is your last finished round, until you start another one, so a refresh keeps its review list.
  Each question can keep a count of review days and the schedule it would have without its most
  recent mock grade. The schedule includes the review level, first study day, last answer time
  and guess mark. It travels with a manual transfer so a blank on another device can replace a
  grade without delaying later practice. A new mock answer replaces this backup.
  If the browser blocks storage at timeout, the result stays on the open page only.
- **Sending is blocked**: the page carries a content security policy. The browser then refuses
  connections, forms, frames and files from every address except the counter below.
  `tests/e2e/us-02-private.sh` proves it.
- **Limits of that block**: it does not stop a link or a change of page, or a picture from the page's own
  folder on GitHub. The page has no code that puts your progress in either.
- **Same address**: browsers share local storage between all sites under `fyodoriv.github.io`. Those are
  other projects of the same author.
- **Browser history**: each checklist and the score page have an address, so your browser's history shows
  that you opened them. A browser that syncs may copy its history. **Delete my data** does not clear it.
- **Extensions**: a browser extension that you
  installed can read any page, this one too.
- **Sync devices** works only when you ask. You can copy a session to the clipboard or save a file.
  Both contain study history, the open round or last review, choices, flags, guesses, scores, dates,
  place and checklist ticks. They contain no tracker data. The app reads clipboard text only when
  you paste. Your clipboard or file service may share that copy with other devices.
  Clipboard history apps may retain the text. Paste only into Paperbeaver. No session data goes in a link or to the counter.
- **Guesses** stay with your answers. Random numbers identify a round and each attempt in browser
  storage and your copies. They keep an older review from changing a later guess.
- **Review flags** belong to one mock. They stay with its saved questions and shuffled choices
  until you discard the mock or replace its results. They do not enter the study history.
- **The website** is hosted by GitHub Pages. GitHub sees your IP address when you open it, as any host
  does ([its privacy statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement)).
  GitHub gives us no list of visitors.
- **The audio book** plays from canada.ca, in your podcast app or a new tab. canada.ca and the podcast app
  see that you play it. Nothing from your progress goes with it.
- **A paperwork tick can show what you apply for** to someone who uses the same browser.
- **It never holds** a name, an ID number or tracker data. The only dates you type are the test
  window dates. The rest are study timestamps.
- **To delete it**: at the bottom of any view, open **What is saved, and how to delete it**, then
  **Delete my data**. Repeat on each device, delete saved files and replace the clipboard contents too. We cannot bring the data back. A backup of your device may still hold it.

The page holds only public facts. Its ticks and the sealed tracker are separate: it never shows
private tracker progress.

## What the website counts

| Count | When | What it holds |
|---|---|---|
| `paperbeaver.visit` | the website loads, at most once a day in one browser | `first` or `again` |
| `paperbeaver.practice` | you finish a practice round | nothing |
| `paperbeaver.mock` | you finish a mock test | nothing |

- **Never sent**: answers, scores, dates, place, ticks, page addresses, or anything that names you.
- **No ID**: each count carries a new random number that is not saved. Nothing in a count links it to another one.
- **To turn it off**: at the bottom of the main pages, untick **Count my visits anonymously**. Your first visit is
  counted before you can do that. To send nothing at all, turn on "Do Not Track" or Global Privacy Control in
  your browser. A browser that cannot save a choice is not counted.
- **Saved for it**: the last day you came, or your "no", in this browser (`paperbeaver-count`).
  **Delete my data** removes the day and keeps the "no". Your next visit then counts as a first one.
- **Who gets it**: PostHog, in the European Union. It sees your internet address, browser type and
  language, like any website, and the time. In theory it could guess from these that two counts came from one
  person. We ask it not to look up a place and not to make a profile.
- **Where it is off**: the Mac app, and the page when you open it from your own computer.
- **Limit**: the browser allows this one address. Harmful code inside the page could misuse it, so the page runs
  only its own script.
- **Proof**: `web/e2e/count.mjs` checks every field that leaves a real browser. Why: [decision 0006](decisions/0006-three-anonymous-counts.md).

## The guided application

This is a trade-off you choose. To guide you, your agent reads your answers.
`citizenship show` hides the ID number fields and anything it does not know, but prints names,
dates, addresses, trips and jobs. A program can still test guesses with `screen`, one per call
([threat-model.md](threat-model.md#not-protected)).
`show --reveal` and `report` give out ID numbers only after Touch ID or your login password.
Your agent's model provider receives what the agent reads, including screens and source files you share.
If you do not want that, use only the tracker.

## Rules for agents

1. Never open `private/paperwork/`, a `.sqv` file or an evidence page.
2. Never copy a personal value into a commit, test, log, issue, PR or memory.
3. Tests and evals use synthetic data with canary strings.

## Backup

The sealed files are useless without the Keychain key. Back up both.
Your paper documents and the official portal stay the real record.
