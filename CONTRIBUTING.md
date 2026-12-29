# Contributing to loonleaf

Thank you for using loonleaf. Start with [`AGENTS.md`](AGENTS.md) for the commands and the gate.
Work is tracked in [GitHub issues](https://github.com/fyodoriv/loonleaf/issues).

## Report problems and ideas

**Fyodor, the author of loonleaf, is glad to get every report.** If something did not work as
expected, or could work better, please say so. You do not need to be sure it is a bug.

### Your agent will offer to do it for you

An agent offers a report when loonleaf fails, surprises it, or could clearly work better.
It never posts on its own:

1. It writes a short draft: what ran, what you expected, what happened, the version, a suggested fix.
2. It runs `agentbrew report --title "<title>" --body-file <draft.md>`. This posts nothing.
   It replaces private details with placeholders and re-scans the text.
3. It shows you the exact title and body, and similar issues, and asks:
   "Post this issue to the loonleaf repo? (yes / edit / no)".
4. Only after your yes does it post (`agentbrew report ... --yes`). A failed re-scan is never posted.
5. A fix needs a second yes. Then it makes the change, runs `scripts/check.sh`, and opens a PR with
   `agentbrew contribute`.

Never put dates, names, ID numbers or application status in a report.

### Do it by hand

Open an issue at <https://github.com/fyodoriv/loonleaf/issues/new> with what you ran, what you
expected, what happened, and the version. Leave out secrets, personal facts and private paths.

### Turn the offers off

`agentbrew report --off` stops the offers on this machine. `agentbrew report --on` turns them on.
