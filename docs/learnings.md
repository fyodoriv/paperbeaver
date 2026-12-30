# Learnings

Append-only. One row per shipped change that had a prediction. Re-check after a week.
Read this before a similar change.

| Date | Change | Predicted | Observed | Lesson |
|---|---|---|---|---|
| 2026-12-29 | split into its own repo | setup under 5 minutes | not measured yet | measure it on the next clean clone |
| 2026-12-29 | one web page for practice and paperwork, public (decision 0005) | 0 comfort problems and 100 % of quotes found | 52 screens with 0 problems; 313 of 313 quotes | a test that counts all questions breaks when a filter arrives; count the filtered list |
| 2026-12-29 | four gaps in the guided citizenship reader (issues #7, #4, #1, #3) | new synthetic tests pass, 1 day counter instead of 2, 0 upload items added by hand next run | tests pass, 1 counter; the next guided run is not done yet | arrival-day sources cannot prove a border day: warn, do not guess |
| 2026-12-29 | review of those fixes: rows the nomads reader skipped in silence | 0 rows vanish without a warning in 40 random files with bad rows (80 files in all) | 0 vanished; an open-ended row had read as 1,221 days instead of 1,045 | a reader that skips a row must say which one, and block |
| 2026-12-29 | second review: the advice to collect again could delete saved trips | a collect with only the fixed row blocks ready | it blocks and names the dropped trip; before, it read 605 days too many as ready | when a message says "run again", test what running again replaces |
| 2026-12-30 | third review: one ledger of what the nomads files showed, one compare | 0 random orders of collect and put read ready with more days than the truth | 28 of 60 sequences failed before, 0 after (0 of 2,800 on 4 more seeds); the sweep found a third case, two look-alike rows with no date | state the invariant and test it with random orders; patching one order at a time missed three |
