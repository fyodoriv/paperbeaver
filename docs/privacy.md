# Privacy

Personal data stays out of git. Details and limits: [threat-model.md](threat-model.md).

## Where data lives

| Data | Location | Leaves the computer? |
|---|---|---|
| Code, questions, official facts | the repo | yes, it holds no personal data |
| Tracker: dates, trips, notes, scans, progress marks | `private/paperwork/`, encrypted | no |
| Application answers and proofs | `private/paperwork/citizenship/`, encrypted | to your agent, if you use the guide |
| Encryption key | macOS Keychain, service `loonleaf`, account `paperwork-key` | no |
| Exam progress | your browser; on the claude.ai page also your private page store | only with the claude.ai page |
| Agent preferences (optional) | `private/profile/`, `private/memory/`, plain text | your agent reads them |

The data folder is, in this order: `LOONLEAF_PRIVATE` (tests), the `data` setting, `private/`.

## Exam progress

- **What it is**: per question, how often you were right or wrong and when it returns; mock test
  scores and times; test-day ticks; your two plan dates.
- **Where**: in this browser (`localStorage`). A running test is kept there too, so a refresh keeps it.
- **On the claude.ai page**: the same progress is also saved in that page's store under your own
  user id. It is shared between devices that open that page. Only you can see it.
- **The local file and the claude.ai page do not share progress** with each other.
- **It never holds** a name, an ID number or tracker data. The only dates you type are the test
  window dates. The rest are study timestamps.
- **To delete it**: clear the site data in your browser. For the page, ask your agent to delete the
  stored record, or delete the page.

The page holds only public facts. It never shows private tracker progress.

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
