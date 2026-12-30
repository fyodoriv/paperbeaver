# Vision

Keep this to one screen. A change is accepted or rejected by reading only this page.

## Problem

People applying for Canadian citizenship must pass a test and track sensitive dates and documents.
The practice tools below do not keep that paperwork sealed on your own computer.

## User

The owner first. Then newcomers to Canada who study for the citizenship test.

## Success

There are two goals: help learners pass, and show practical AI engineering.

### 1. Learners pass

- **Metric**: the learner passes the real test on the first try.
- **Target**: yes, for each learner who was "ready" in the app (all three checks done).
- **Measured by**: the official result page, reported by the learner. No result is collected.
  The early signal is in the app: 18 or more of 20 in 3 mock tests in a row.
- **Use**: 20 finished mock tests in 28 days by 2027-06-30, from the
  [anonymous counts](privacy.md#what-the-website-counts).

### 2. It shows practical AI engineering

AI agents write most of this project. The goal is to show, with numbers, how to make that safe to trust.

| What it shows | Metric | Now | Target | Command |
|---|---|---|---|---|
| Grounded facts: code checks that each AI-written question has its quote on an official page | questions with a quote found | 338 of 341; 3 not checked, their one page can be late | all | `node scripts/check-guide.mjs` |
| Evals: a real model is graded on the rules for agents | cases that pass every run (5 runs each) | Claude Sonnet 20 of 22, Haiku 18 of 22, local qwen3:14b 6 of 22, one of them on a one-step rule that code cannot check; 10 newer cases not run ([results](../evals/README.md#results)) | 90 % by 2027-01-31 | `evals/run.sh --model claude:sonnet` |
| Guardrails: the tracker refuses to show or change private values for an agent | private tracker commands that an agent can run | 0 | 0 | `bash tests/e2e/us-03-agent-refused.sh` |
| A write-up others can learn from | one page with the design, the numbers and what failed | [one page](how-agents-built-this.md), not yet tried on 3 readers | by 2027-02-28 | [issue](https://github.com/fyodoriv/paperbeaver/issues/24) |

New work must serve one of the two goals. When two tasks are equal, take the one that shows more AI engineering.

## Non-goals

- Legal advice.
- Filling or sending government forms alone. The person types ID numbers, pays, signs and submits.
- Storing tracker data online.

## Kill criteria

The anonymous counts and the commands above answer most of these. The last one needs a learner to tell us.
Visits include the owner and repeat visitors, so the numbers are a high estimate. Review on each date.

- **2027-03-31**: stop if `node scripts/check-guide.mjs` or `bin/paperbeaver sources --live` has
  reported changed facts for more than 30 days with no fix.
- **2027-06-30**: archive if nobody finished a mock test in the last 60 days (`paperbeaver.mock`).
- **2027-12-31**: drop newcomer features if there were fewer than 10 first visits in 90 days (`paperbeaver.visit`, `first`).
- **Any time**: remove the score estimate if a "ready" learner fails the real test.

## Prior art

Pages opened on 2026-12-29.

| Tool | Overlap | Verdict |
|---|---|---|
| [IRCC study page](https://www.canada.ca/en/immigration-refugees-citizenship/services/canadian-citizenship/test/study.html) | official guide, test rules | use as the source of truth |
| [Discover Canada study questions](https://www.canada.ca/en/immigration-refugees-citizenship/corporate/publications-manuals/discover-canada/read-online/study-questions.html) | 31 static sample questions, 3 with choices | link it; too few to train with |
| [apnatoronto practice test](https://www.apnatoronto.com/canadian-citizenship-test/) | question sets and mock tests | good for extra practice |
| [Citizenship Counts quiz](https://citizenshipcounts.ca/quiz) | timed and random quizzes, study guide, IRCC funded | good for extra practice |

Not checked: V-Test and passthecanadiantest. No page of theirs was found or opened.

Build the rest: spaced review, a day plan, a quote for each guide question, one offline file, and
a sealed tracker.
