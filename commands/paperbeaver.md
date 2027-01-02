---
description: Open paperbeaver and say what needs you now
---

From the repo root:

1. Run `bin/paperbeaver`. It builds what changed and opens the app.
2. Run `bin/paperbeaver list`.
3. Answer first: **what needs the person now**. The next step of each process they care about, and
   whether they want today's questions. Ask which processes matter if you do not know. Never guess.
4. Then list the features, one line each:

| Say | When to use it | How you run it |
|---|---|---|
| Study for the test | before the citizenship test | skill `citizenship-test`; `bin/paperbeaver` |
| Rehearse a timed test | to practice skipping and returning to questions | choose **Take a mock test**, then **Flag for review** and use the numbered list |
| Try every question in a day | after the daily goal or any round | choose **Keep studying** on Today or the results page |
| Review a lucky guess | when you were unsure | tap **I guessed** by the answer to bring a correct guess back in **Today** |
| Listen to the book | a walk, a drive, chores | `bin/paperbeaver listen`; skill `listen` |
| Tick paperwork steps on a page | no private dates needed | `bin/paperbeaver`, view **Paperwork** |
| Study on another device | away from the Mac | open **Sync devices** → **Copy session**, then **Paste session** on the other device |
| See what is left | any time | `bin/paperbeaver list`, `bin/paperbeaver show <process>` |
| Read the public checklist | before you start a process | `bin/paperbeaver steps <process>` |
| Tick a step | after you do it | `bin/paperbeaver mark <process> <item> done` |
| Check your days in Canada | before you sign | `bin/paperbeaver presence citizenship` (yes, no, or not certain) |
| Fill in the application | when you apply | skill `citizenship-application`; `bin/paperbeaver citizenship status` |
| Check the facts | before you rely on a fee or rule | `bin/paperbeaver sources --live` |
| Check the sealed folder | when a save fails | `bin/paperbeaver doctor` |

Dates, trips and scans: only the person enters them, in their own Terminal
(`bin/paperbeaver set|trip|attach …`). Give them the exact command.

To change a setting: `bin/paperbeaver config set <key> <value>` (see `bin/paperbeaver config`).

Never publish the page as a claude.ai artifact ([decision 0005](../docs/decisions/0005-one-web-page.md)).
