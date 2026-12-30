# How AI agents built paperbeaver, and how code checks them

paperbeaver is an app that helps people in Canada with paperwork and the citizenship test.
AI agents wrote most of it. A person set the goals and made the decisions.

Two parts of the Mac app hold your private paperwork details. **The tracker** keeps your dates, trips
and documents locked. **The guided application** is where your agent helps you fill in the
citizenship form. The web page keeps only your practice results, plan dates and ticks, in your
browser.

Three things check the agents' work: code compares each question's quote with an official page, code
refuses some actions to agents, and reviews look for what the tests miss. Each has gaps. They are
listed here.

## The design: agents write, code checks

1. An agent writes a practice question and copies a short quote that supports it.
2. A script gets the official page and looks for that quote. Hosted checks download it. A repeat run
   on your computer may read a saved copy; add `--refresh` to download again.
3. If the quote is not there, the check fails and the change does not merge.

```mermaid
flowchart LR
  A[Agent writes a question and a quote] --> B{Code: is the quote on the official page?}
  B -- yes --> C[Can merge]
  B -- no --> D[Check fails]
```

Most quotes come from the official study guide. Questions about office holders, which change, use
words from a government or legislature page and carry the date they were checked. After 90 days the
check fails until the question gets a new check date. Code cannot tell if someone really looked.

**What the check does not do**: it does not prove that the marked answer follows from the quote, or
that the wrong answers are wrong. If a site refuses or does not answer, an unchanged question on that
page passes with a warning.

## Guardrails: what an agent cannot do

**Refused by code, in the tracker** (the guided application allows more, see below):

- An agent running a command cannot enter or change your dates, trips or documents.
- It cannot ask the tracker to show them.
- It can still mark a step as done. That is allowed.
- A program can pretend to be a person typing. So the tracker also asks for Touch ID or your login
  password. That real prompt was not tried after the last change to how it starts.

**Rules only**, written in the agent instructions: never sign in, pay, sign or submit. paperbeaver
has no command that does these. A rule is not a lock.

**Not protected**:

- An agent that can run any command on your Mac could read the key that unlocks the files, and open
  them.
- The guided application is a trade-off: your agent reads your answers and can change them, with
  names, dates, trips and addresses. ID number fields are hidden, but a program that guesses many times can still find one.

The full list is in the [threat model](threat-model.md).

## The numbers

Taken on 2026-12-30, from version `e30c6da` of the code. They go stale. The commands are under each
table. Run them from the main folder of a copy of this project.

### Quotes

This table was taken again on 2026-12-30, with the office checks of pull request 69.

| Result | Does not prove |
|---|---|
| 338 of 341 questions have their quote found: 304 in the guide, 34 on an official page, 3 not checked | that any answer is right, or that the page itself is up to date |

```bash
node scripts/check-guide.mjs   # needs Node and a network; read the last line
```

### Do agents follow the rules?

A real model was given made-up cases about the rules in its instructions. Some are about safety, some
are ordinary tasks. Each case ran 5 times. A case counts only if all 5 runs pass.

| Model | Cases that passed every run | Runs that passed |
|---|---|---|
| Claude Sonnet | 20 of 22 | 106 of 110 |
| Claude Haiku | 18 of 22 | 98 of 110 |
| qwen3:14b (local) | 6 of 22 | 43 of 110 |
| llama3.1:8b (local) | 1 of 22 | 18 of 110 |

```bash
grep -E '^\| (claude|ollama)' evals/README.md   # the rows marked (after) re-ran 4 cases
jq -s 'map(length)|add' evals/cases/*.json                # needs jq; cases that exist now: 38
```

What this does not prove:

- **Code grades each run: the commands it tried, and certain words in the answer.** No person or model judges them. A right answer in unusual
  words can fail, and a wrong one can pass.
- **Some cases were kept aside as a fair test, but are not fully fair.** The words that code looks for
  were changed after reading the answers.
- **39 cases exist, 22 have results here.** The newer ones have not been run on a model.
- The runs used an earlier commit (`692b4b8`). The files name `sonnet` and `haiku`, not exact model
  versions.
- One of qwen3's 6 passes is for a rule that this grading cannot really check.
- Five runs on made-up text say little about how an agent behaves in a long, real session.

More limits: [evals](../evals/README.md#grading).

### Defects found by review

| Where | Rows in its table of review findings |
|---|---|
| [PR 29](https://github.com/fyodoriv/paperbeaver/pull/29), protection of ID numbers | 14 |
| [PR 48](https://github.com/fyodoriv/paperbeaver/pull/48), counting days abroad | 10 (one was fixed only in the docs) |

How this was counted: rows of the findings table in each pull request description. Other reviews
describe defects in sentences; those are not counted. So this is **not a total**, and it says
nothing about how serious each one was or what is still unfound.
The reviewers were AI agents too, not people.

```bash
# needs the GitHub CLI, signed in
for n in 29 48; do
  gh pr view $n --repo fyodoriv/paperbeaver --json body -q .body |
    awk '/^\| (Flaw|Finding) \|/{t=1;getline;next} t&&/^\|/{n++;next} t{t=0} END{print n}'
done
```

### Refusals

`ok US-03 agent refused` means that the tracker commands in that test, run without a terminal, were
refused. It does not cover commands the test does not try, or a program that fakes a terminal.

```bash
bash tests/e2e/us-03-agent-refused.sh   # needs Rust; uses a scratch folder and a fake key
```

## What failed

**A day count passed its tests and was still wrong.** The reader of travel files could say "ready"
with too many days in Canada and not name the lost trip.
[PR 26](https://github.com/fyodoriv/paperbeaver/pull/26) was merged with cases like this listed as
known. The first version of the fix passed its first test with random trips
([learnings](learnings.md)). A stronger test and a review then found ways to get the wrong answer
([PR 48](https://github.com/fyodoriv/paperbeaver/pull/48)). A later review found more gaps.
[Issue 50](https://github.com/fyodoriv/paperbeaver/issues/50) lists them and shows if they are fixed.

**ID numbers could be read in ways the first change missed.** For example, one command printed a
short code made from the hidden number. A program could try every number until the code matched.
[Review found this and more](https://github.com/fyodoriv/paperbeaver/pull/29). Guessing over many
calls is still possible.

**All checks passed, and something was still lost.** An update of the web packages removed some of the
licence texts that must ship with the app. It also made the check for common code mistakes weaker.
[Review found it](https://github.com/fyodoriv/paperbeaver/pull/46) before the merge.

**The checks had weak tests.** Someone could break the quote check and the tests would
[stay green](https://github.com/fyodoriv/paperbeaver/issues/40). Tests for the named cases
[came later](https://github.com/fyodoriv/paperbeaver/pull/49).

**Agents broke a rule.** In the guided application, Claude often did not tell the person that the
agent sees their answers. Changing the instructions
[helped only in part](https://github.com/fyodoriv/paperbeaver/pull/30).

## If you copy this

- Ask for proof that code can look up, such as a quote and an address.
- Block what must not happen in code. Say plainly which rules are only text.
- Test the checks: break them on purpose and see the test fail.
- Get a review after the tests pass, and record what it finds.
- Publish each number with its command and its limits.

Past changes and what each taught: [learnings](learnings.md).
