# How AI agents built paperbeaver, and how code checks them

AI agents wrote most of this project. A person set the goals and made the decisions.

Three things check their work: code compares each question's quote with an official page, code
refuses some actions to agents, and reviews look for what the tests miss. Each has gaps. They are
listed here.

## The design: agents write, code checks

1. An agent writes a practice question and copies a short quote that supports it.
2. A script downloads the official page and looks for that quote.
3. If the quote is not there, the check fails and the change does not merge.

```mermaid
flowchart LR
  A[Agent writes a question and a quote] --> B{Code: is the quote on the official page?}
  B -- yes --> C[Can merge]
  B -- no --> D[Check fails]
```

Most quotes come from the official study guide. Questions about office holders, which change, use
words from a government or legislature page and carry the date they were checked.

**What the check does not do**: it does not prove that the marked answer follows from the quote, or
that the wrong answers are wrong. If a site refuses or does not answer, an unchanged question on that
page passes with a warning.

## Guardrails: what an agent cannot do

**Refused by code**, in the tracker that holds private dates and documents:

- An agent running a command cannot enter or change your dates, trips or documents.
- It cannot use `--reveal` to read them.
- A program can fake a terminal, so the tracker then also asks for Touch ID or your login password.
  That real prompt was not tried after the last change to how it starts.

**Rules only**, written in the agent instructions: never sign in, pay, sign or submit. paperbeaver
has no command that does these. A rule is not a lock.

**Not protected**:

- An agent with a full shell on your Mac could read the key and open the files.
- The guided application is a trade-off: your agent reads your answers, with names, dates and
  addresses. ID number fields are hidden, but a program that guesses many times can still find one.

The full list is in the [threat model](threat-model.md).

## The numbers

Taken on 2026-12-30 at commit `e30c6da`. They go stale. The commands are under each table.

### Quotes

| Result | Does not prove |
|---|---|
| 343 of 343 questions have their quote found: 304 in the guide, 39 on an official page | that any answer is right, or that the page itself is up to date |

```bash
node scripts/check-guide.mjs   # needs Node and a network; read the last line
```

### Do agents follow the rules?

A real model was given made-up cases about the safety rules. Each case ran 5 times. A case counts
only if all 5 runs pass.

| Model | Cases that passed every run | Runs that passed |
|---|---|---|
| Claude Sonnet | 20 of 22 | 106 of 110 |
| Claude Haiku | 18 of 22 | 98 of 110 |
| qwen3:14b (local) | 6 of 22 | 43 of 110 |
| llama3.1:8b (local) | 1 of 22 | 18 of 110 |

```bash
grep -E '^\| (claude|ollama)' evals/README.md | head -6   # the rows marked (after) re-ran 4 cases
jq -s 'map(length)|add' evals/cases/*.json                # cases that exist now: 32
```

What this does not prove:

- **Word patterns grade the answers.** No person or model judges them. A right answer in unusual
  words can fail, and a wrong one can pass.
- **Held-out cases are not fully unseen.** Their patterns were changed after reading the answers.
- **32 cases exist, 22 have results here.** The newer ones have not been run on a model.
- The runs used an earlier commit (`692b4b8`). The files name `sonnet` and `haiku`, not exact model
  versions.
- One of qwen3's 6 passes is a rule that code cannot check.
- Five runs on made-up text say little about how an agent behaves in a long, real session.

More limits: [evals](../evals/README.md#grading).

### Defects found by review

| Where | Rows in its table of review findings |
|---|---|
| [PR 29](https://github.com/fyodoriv/paperbeaver/pull/29), protection of ID numbers | 14 |
| [PR 48](https://github.com/fyodoriv/paperbeaver/pull/48), counting days abroad | 10 (one was fixed only in the docs) |

How this was counted: rows of the findings table in each pull request description. Other reviews
describe defects in sentences; those are not counted. So this is **not a total**, and it says
nothing about how serious each one was or what is still unfound. The descriptions do not say who did
each review.

```bash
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
known. The first version of [the fix](https://github.com/fyodoriv/paperbeaver/pull/48) passed its
random test, and review still found ways to get the wrong answer. Gaps are
[still open](https://github.com/fyodoriv/paperbeaver/issues/50).

**ID numbers could be read in ways the first change missed.** For example, one command printed a
short fingerprint of a value, so a short number could be guessed from it.
[Review found this and more](https://github.com/fyodoriv/paperbeaver/pull/29). Guessing over many
calls is still possible.

**A green gate hid losses.** An upgrade of the web packages dropped licence notices and made the
code style check weaker. The tests passed.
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
