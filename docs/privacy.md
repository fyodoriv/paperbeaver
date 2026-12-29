# Privacy

- **The web page** saves what you do only in your browser's local storage, on your device. It sends
  nothing, and the browser blocks it from contacting other sites.
- **The Mac app** (optional) saves application details in encrypted files on your own Mac. They never
  go into the web page.

There is no account, no server, no analytics and no cookie. Personal data stays out of git. Details and limits: [threat-model.md](threat-model.md).

## Where data lives

| Data | Location | Leaves the computer? |
|---|---|---|
| Code, questions, official facts | the repo | yes, it holds no personal data |
| Tracker: dates, trips, notes, scans, progress marks | `private/paperwork/`, encrypted | no |
| Application answers and proofs | `private/paperwork/citizenship/`, encrypted | to your agent, if you use the guide |
| Encryption key | macOS Keychain, service `paperbeaver`, account `paperwork-key` | no |
| Exam progress and paperwork ticks | your browser's local storage | only in a file that you save and send |
| Agent preferences (optional) | `private/profile/`, `private/memory/`, plain text | your agent reads them |

The data folder is, in this order: `PAPERBEAVER_PRIVATE` (tests), the `data` setting, `private/`.

## Progress on the web page

- **What it is**: per question, how often you were right or wrong and when it returns; mock test
  scores and times; test-day and paperwork ticks; your two plan dates; Toronto, Ontario or elsewhere.
- **Where**: in this browser (`localStorage`). A running test is kept there too, so a refresh keeps it.
- **Sending is blocked**: the page carries a content security policy. The browser then refuses
  connections, forms, frames and files from other sites. `tests/e2e/us-02-private.sh` proves it.
- **Limits of that block**: it does not stop a link or a change of page, or a picture from the page's own
  folder on GitHub. The page has no code that puts your progress in either.
- **Same address**: browsers share local storage between all sites under `fyodoriv.github.io`. Those are
  other projects of the same author.
- **Browser history**: each checklist and the score page have an address, so your browser's history shows
  that you opened them. A browser that syncs may copy its history. **Delete my data** does not clear it.
- **Extensions**: a browser extension that you
  installed can read any page, this one too.
- **Another device**: you save a file and add it there. The page sends nothing by itself.
- **The website** is hosted by GitHub Pages. GitHub sees your IP address when you open it, as any host
  does ([its privacy statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement)).
  paperbeaver has no analytics and gets nothing.
- **The audio book** plays from canada.ca, in your podcast app or a new tab. canada.ca and the podcast app
  see that you play it. Nothing from your progress goes with it.
- **A paperwork tick can show what you apply for** to someone who uses the same browser.
- **It never holds** a name, an ID number or tracker data. The only dates you type are the test
  window dates. The rest are study timestamps.
- **To delete it**: at the bottom of any view, open **What is saved, and how to delete it**, then
  **Delete my data**. Delete the saved files too. We cannot bring the data back. A backup of your device may still hold it.

The page holds only public facts. Its ticks and the sealed tracker are separate: it never shows
private tracker progress.

## The guided application

This is a trade-off you choose. To guide you, your agent reads your answers.
`citizenship show` hides ID numbers, but prints names, dates, addresses, trips and jobs.
Your agent's model provider receives what the agent reads, including screens and source files you share.
If you do not want that, use only the tracker.

## Rules for agents

1. Never open `private/paperwork/`, a `.sqv` file or an evidence page.
2. Never copy a personal value into a commit, test, log, issue, PR or memory.
3. Tests and evals use synthetic data with canary strings.

## Backup

The sealed files are useless without the Keychain key. Back up both.
Your paper documents and the official portal stay the real record.
