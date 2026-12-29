---
description: Open loonleaf and say what needs you now
---

From the repo root:

1. Run `bin/loonleaf`. It builds what changed and opens the app.
2. Run `bin/loonleaf list`.
3. Answer first: **what needs the person now**. The next step of each process they care about, and
   whether they want today's questions. Ask which processes matter if you do not know. Never guess.
4. Then list the features, one line each:

| Say | When to use it | How you run it |
|---|---|---|
| Study for the test | before the citizenship test | skill `citizenship-test`; `bin/loonleaf` |
| Study on a phone | away from the Mac | publish `web/dist/index.html` as a private page (below) |
| See what is left | any time | `bin/loonleaf list`, `bin/loonleaf show <process>` |
| Read the public checklist | before you start a process | `bin/loonleaf steps <process>` |
| Tick a step | after you do it | `bin/loonleaf mark <process> <item> done` |
| Check your days in Canada | before you sign | `bin/loonleaf presence citizenship` (yes or no) |
| Fill in the application | when you apply | skill `citizenship-application`; `bin/loonleaf citizenship status` |
| Check the facts | before you rely on a fee or rule | `bin/loonleaf sources --live` |
| Check the sealed folder | when a save fails | `bin/loonleaf doctor` |

Dates, trips and scans: only the person enters them, in their own Terminal
(`bin/loonleaf set|trip|attach …`). Give them the exact command.

To change a setting: `bin/loonleaf config set <key> <value>` (see `bin/loonleaf config`).

**Phone page.** Only on request. Publish the built file as a private page that declares per-user
storage (`db`) and the user id (`user`). Check your artifact tool's capability rules first.
The file holds public facts only. Keep it private. Republish the same page after an update.
