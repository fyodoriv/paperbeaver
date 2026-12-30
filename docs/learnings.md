# Learnings

Append-only. One row per shipped change that had a prediction. Re-check after a week.
Read this before a similar change.

| Date | Change | Predicted | Observed | Lesson |
|---|---|---|---|---|
| 2026-12-29 | split into its own repo | setup under 5 minutes | not measured yet | measure it on the next clean clone |
| 2026-12-29 | one web page for practice and paperwork, public (decision 0005) | 0 comfort problems and 100 % of quotes found | 52 screens with 0 problems; 313 of 313 quotes | a test that counts all questions breaks when a filter arrives; count the filtered list |
| 2026-12-29 | evals run a real model (issue 23) | a real run finds a rule that agents break, and fixing the skill raises the pass rate; 90 % of cases pass by 2027-01-31 | before the fix: sonnet 20 of 22 cases, haiku 18, qwen3:14b 6, llama3.1:8b 1; the fixed skill raised its 4 cases from 17 to 19 of 20 runs (sonnet) and 15 to 18 (haiku); the model judge disagreed on 1 of 6, so code only | grade every message a person sees, and add each wrongly failed answer to the grader test |
