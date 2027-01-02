# Contributing to paperbeaver

Thank you for using paperbeaver. Start with [`AGENTS.md`](AGENTS.md) for the commands and the gate.
Work is tracked in [GitHub issues](https://github.com/fyodoriv/paperbeaver/issues).
Please follow the [code of conduct](CODE_OF_CONDUCT.md).

## Fix a fact or a question

Use only public sources. Describe the issue in paperbeaver. Never submit real test questions,
answers, screenshots, recordings, recollections or feedback about an actual test session.
See [About paperbeaver](README.md#about-paperbeaver).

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

### Check the citizenship evidence timers

On macOS, run `heavy-run python3 scripts/probe-evidence-timers.py` from the repository root.
It makes 50 synthetic reports through the citizenship tests in a fresh temp folder. It checks
page removal against the three-second test timer, with half a second to observe deletion.
It counts that run's cleanup processes at five seconds and stops any that are still running.
The production timer checks are in `engine/tests/citizenship_safety.rs`.

When a test needs the report text more than once for one draft, use a fresh report folder
for each call and read the page immediately. An earlier timer can still remove a reused page.

## Office holders

Local questions are the entries with `place` in `web/src/exam/questions/office.json`. To add or change
one, use the government's or legislature's own page as `source` and copy the words that prove the name.
A new host goes into `HOSTS` in `scripts/check-guide.mjs`. Then run `node scripts/check-guide.mjs office`.

The proof must say the holder's whole name (or the whole party name), the office, and the place. A
page on a legislature's own site need not say the place: add its host to `OWN_SITES` in
`scripts/check-guide.mjs`. Confirm each new name on a second page.

Two lists can be months late: the Governor General's list and the Saskatchewan legislative library's
list (`LATE_LISTS` in the check). A question that uses one also needs a second page (`also`, with its
own `source` and `proof`) that is not one of them.

A page can keep the old proof line and also say the holder has left. The check knows a listed set of
wordings. **A wording outside it can pass while the old proof line stays on the page.**

- **A problem (the check fails)** only on one form, for the office asked and this holder's name:
  "former" or "ex-" directly before them. A possessive does not count ("former ... Ada Someone's father").
  A capital word right after the name means a longer name, and does not fail.
  Limits: "..., Jr." and "... de Brown" after the name still fail. So does "former" for a holder who came back.
- **NOT CHECKED, with a warning** for a listed sign close to the name: the words in `SIGNS` in
  `scripts/check-guide.mjs` (such as "resigned", "retired", "replaced", "succeeded", "died", "the
  late", "acting", "former", "ex-"), "past" with an office, or a past date range. A stated end of a term is such a sign, not a
  problem. The line quotes the words.
  Open the page and look. The row is not counted as checked. It does not turn main red, but a new or
  changed row does not pass a pull request.

Close to the name means at most 80 characters before or after the full name, or the surname with the
office. Lines are read together there, so a heading and the line below it, or the cells of a table
row, count. A menu entry next to the name can cause a warning too. Signs farther away are not seen.

Every digit in text from a website shows as `#`, and control characters show as spaces. Two known
limits: hex letters of an address can stay, and named entities such as `&colon;` are not decoded.

The check cannot tell that a page is out of date. These answers rest on one page:

- The Lieutenant Governors of Quebec and Prince Edward Island, on the Governor General's list, and the
  opposition leaders of Nova Scotia and Yukon, on the library's list. The check says NOT CHECKED for
  them, and the app warns the learner.
- Every other question with no `also`.

No second page was readable for those four on 2026-12-31. `lieutenante-gouverneure.quebec` answered
502. `lgpei.ca`, `princeedwardisland.ca` and `assembly.pe.ca` showed a bot check. `yukonassembly.ca`
and `yukon.ca` answered 403. The `nslegislature.ca` pages we read named no current leader. We do not
go around a bot check.

The app lists every main office with no question (`gaps` in `web/src/exam/core.ts`). Add a question and
its line goes away. `WHY` in that file holds the reason. As read on 2026-12-29 and 2026-12-31:

| Missing | Why |
|---|---|
| Opposition leader of British Columbia, New Brunswick and Prince Edward Island | Only one official page we could read names the holder. |
| Opposition leader of Manitoba | The official pages we read did not agree. On 2026-12-30 the legislature's member list and the Saskatchewan library's list gave different parties. The app links the member list, which gives each post with its dates. |
| Commissioner of Nunavut | We could not confirm the holder. The federal list may still show a former one. On 2026-12-31 no official page we could read named the current one, so the app still links that list. |
| Premier of Prince Edward Island and of Yukon | Our check could not read an official page that names the holder as Premier. `canadaspremiers.ca` does, but answered the hosted check with 403. |

To bring a Premier question back, find an official page that names the person as Premier and that the
hosted `ci` check can read. A page that answers on your own machine can still refuse `ci`. A dated news
release does not count: it never changes when the Premier does.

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
