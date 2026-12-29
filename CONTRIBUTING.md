# Contributing to paperbeaver

Thank you for using paperbeaver. Start with [`AGENTS.md`](AGENTS.md) for the commands and the gate.
Work is tracked in [GitHub issues](https://github.com/fyodoriv/paperbeaver/issues).
Please follow the [code of conduct](CODE_OF_CONDUCT.md).

## Fix a fact or a question

You do not need to code: open a
[wrong fact report](https://github.com/fyodoriv/paperbeaver/issues/new?template=wrong-fact.yml) with
the official page.

## Change the code

1. Fork the repo and run `scripts/setup.sh`.
2. Make a branch, then change code, tests and docs together.
3. Run `scripts/check.sh`. It must pass.
4. Open a pull request. The template asks for what is needed.

Your change is shared under the [project license](LICENSE). By opening a pull request you also let the
maintainer license it under other terms, including paid commercial licences.

## Add your province

Local questions cover Ontario and Toronto. To add yours, copy an entry with `place` in
`web/src/exam/questions/office.json`, add the place to `PLACES` in `web/src/exam/core.ts`, and use an
official page as `source`. Add its host to `HOSTS` in `scripts/check-guide.mjs`, and a link to your
representative in `web/src/exam/TestDay.tsx`. Then run `node scripts/check-guide.mjs office`.

## Report problems and ideas

**Fyodor, the author of paperbeaver, is glad to get every report.** If something did not work as
expected, or could work better, please say so. You do not need to be sure it is a bug.

### Your agent will offer to do it for you

An agent offers a report when paperbeaver fails, surprises it, or could clearly work better.
It never posts on its own:

1. It writes a short draft: what ran, what you expected, what happened, the version, a suggested fix.
2. It runs `agentbrew report --title "<title>" --body-file <draft.md>`. This posts nothing.
   It replaces private details with placeholders and re-scans the text.
3. It shows you the exact title and body, and similar issues, and asks:
   "Post this issue to the paperbeaver repo? (yes / edit / no)".
4. Only after your yes does it post (`agentbrew report ... --yes`). A failed re-scan is never posted.
5. A fix needs a second yes. Then it makes the change, runs `scripts/check.sh`, and opens a PR with
   `agentbrew contribute`.

Never put dates, names, ID numbers or application status in a report.

### Do it by hand

Open an issue at <https://github.com/fyodoriv/paperbeaver/issues/new> with what you ran, what you
expected, what happened, and the version. Leave out secrets, personal facts and private paths.

### Turn the offers off

`agentbrew report --off` stops the offers on this machine. `agentbrew report --on` turns them on.
