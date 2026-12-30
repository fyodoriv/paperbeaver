# Learnings

Append-only. One row per shipped change that had a prediction. Re-check after a week.
Read this before a similar change.

| Date | Change | Predicted | Observed | Lesson |
|---|---|---|---|---|
| 2026-12-29 | split into its own repo | setup under 5 minutes | not measured yet | measure it on the next clean clone |
| 2026-12-29 | one web page for practice and paperwork, public (decision 0005) | 0 comfort problems and 100 % of quotes found | 52 screens with 0 problems; 313 of 313 quotes | a test that counts all questions breaks when a filter arrives; count the filtered list |
| 2026-12-29 | dead source links fail the check; ceremony facts moved to live pages (#21, #5) | exit 3 on an unreachable page; 0 UNREACHABLE and 0 CHANGED | 49 OK, 1 MANUAL, exit 0; review: blank pages now unread, Confirmation of PR back, lost card covered | a page can 404 while canada.ca still links to it; the check must fail, not only print |
