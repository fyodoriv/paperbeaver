# Learnings

Append-only. One row per shipped change that had a prediction. Re-check after a week.
Read this before a similar change.

| Date | Change | Predicted | Observed | Lesson |
|---|---|---|---|---|
| 2026-12-29 | keep the score review on reload, ask before a round is dropped (#19) | 0 navigation problems with the new steps | 257 checks, 0 problems, local Chromium | the finished round fits in the old saved item; an old page reads it as "no open round" |
| 2026-12-29 | split into its own repo | setup under 5 minutes | not measured yet | measure it on the next clean clone |
| 2026-12-29 | one web page for practice and paperwork, public (decision 0005) | 0 comfort problems and 100 % of quotes found | 52 screens with 0 problems; 313 of 313 quotes | a test that counts all questions breaks when a filter arrives; count the filtered list |
| 2026-12-29 | four gaps in the guided citizenship reader (issues #7, #4, #1, #3) | new synthetic tests pass, 1 day counter instead of 2, 0 upload items added by hand next run | tests pass, 1 counter; the next guided run is not done yet | arrival-day sources cannot prove a border day: warn, do not guess |
| 2026-12-29 | review of those fixes: rows the nomads reader skipped in silence | 0 rows vanish without a warning in 40 random files with bad rows (80 files in all) | 0 vanished; an open-ended row had read as 1,221 days instead of 1,045 | a reader that skips a row must say which one, and block |
| 2026-12-29 | second review: the advice to collect again could delete saved trips | a collect with only the fixed row blocks ready | it blocks and names the dropped trip; before, it read 605 days too many as ready | when a message says "run again", test what running again replaces |
| 2026-12-30 | third review: one ledger of what the nomads files showed, one compare | 0 random orders of collect and put read ready with more days than the truth | 28 of 60 sequences failed before, 0 after (0 of 2,800 on 4 more seeds); the sweep found a third case, two look-alike rows with no date | state the invariant and test it with random orders; patching one order at a time missed three |
| 2026-12-29 | office-holder questions for every province and territory (#20) | 2 or more checked questions in each of 13 places, 0 problems | 13 of 13 places (30 new questions), 0 problems; review: unnamed gaps looked complete, so the app now names each one | read every page: several premiers had changed, and a government's own page can be stale next to its legislature's |
| 2026-12-29 | dead source links fail the check; ceremony facts moved to live pages (#21, #5) | exit 3 on an unreachable page; 0 UNREACHABLE and 0 CHANGED | 49 OK, 1 MANUAL, exit 0; review: blank pages now unread, Confirmation of PR back, lost card covered | a page can 404 while canada.ca still links to it; the check must fail, not only print |
| 2026-12-29 | a refused page is NOT CHECKED, not a stop (#33) | 0 gate failures from 403, 429 or 5xx in the next 20 PR runs | 403, 429, 503 exit 0 on a fake server; 404, 410 and a wrong quote exit 1 | one site refusing the runner must not hide the other quotes, and offline must still fail |
| 2026-12-29 | a quote nobody looked for does not merge (#34 review) | each broken copy of the check fails its test | 8 of 8 broken copies fail; the first test caught 1 of 6 | a warning needs a limit, and a test of a warning must check what is not counted |
| 2026-12-29 | the count story waits for the counts, not for time (#28) | the same loop fails less often than before | at 2 at once: 4 of 20 before, 4 of 20 after; after it, all 4 are click timeouts on a loaded Mac and no count check fails | a test that reloads must first see the request it expects; a test that clicks shuffled choices must click the right one |
