# User stories

Each story is something a person does end to end. Each case names its test.
A test in `tests/e2e/` runs the real app. The others are named tests in the web app or the engine.
`scripts/check-docs.sh` fails when this file and the tests drift apart.
The Mac app sends no telemetry and the website sends only [three anonymous counts](privacy.md#what-the-website-counts), so most metrics below are read by the person or by the gate.

## US-01: Set up

- **As** a new user or agent, **I want** one setup command, **so that** I can start in minutes.
- **Metric**: minutes from clone to a passing `scripts/doctor.sh`. **Target**: under 5.

| Case | Test |
|---|---|
| happy | `tests/e2e/us-01-setup.sh` |
| error: a tool is missing and the doctor says how to fix it | `tests/e2e/us-01-missing-tool.sh` |
| error: Node is too old or reports no version; the doctor and setup say so, the tracker still installs, and a page built before still opens | `tests/e2e/us-01-old-node.sh` |

## US-02: Study for the citizenship test

- **As** a learner, **I want** to practice and take timed mock tests on one page, **so that** I pass on the first try.
- **Metric**: pass on the first try. **Target**: yes. Guard: 0 problems from the comfort check.

| Case | Test |
|---|---|
| happy: every view works on phone and desktop | `tests/e2e/us-02-study.sh` |
| See the unofficial practice label on questions and scores. Return from a scrolled round with the title and question visible, even after opening Practice from the address bar. | `web/src/test/app.test.tsx`: "an unofficial round", "a full mock test" and `tests/e2e/us-02-navigation.sh` |
| Open About paperbeaver on any view. See the public sources, the ban on disclosing test content, test-day rules and copyright references without changing an answer. | `web/src/test/app.test.tsx`: "About explains public sources" |
| Shuffle within each topic and between equally due reviews. Mix every answer list on a new attempt. Keep the order on reload and transfer. | `web/src/test/shuffle.test.tsx` and `web/src/test/core.test.ts`: "options shuffle", "today shuffles" |
| Flag even a blank mock question, find it by number and change the answer. Flags travel with the mock and do not schedule future study. | `web/src/test/app.test.tsx`: "a mock lets me flag", "sync mock both ways" |
| Use a number key to select a mock answer. The next arrow key moves from that answer. Held keys and Sync controls leave answers alone. See keyboard focus on the current number and return to the question after Keep going. | `web/src/test/app.test.tsx`: "a mock lets me flag", "shortcut preserves intended selection", "confirmation restores focus" and `tests/e2e/us-02-navigation.sh` |
| Hover at the bottom of a button. The button stays under the pointer. | `tests/e2e/us-02-navigation.sh` and `web/e2e/comfort.mjs` |
| Keep studying after Today or a mock, cover every question in one day, then review weaker and older answers | `web/src/test/core.test.ts`: "keep studying" and `web/src/test/app.test.tsx`: "Keep studying", "the last new questions" |
| moving around: every view by tap, Back, Forward, reload, direct link, wrong link, new tab and keyboard | `tests/e2e/us-02-navigation.sh` |
| Windows and Android: the same steps in Edge, Chrome and Firefox, and with the Back button of an Android phone | `.github/workflows/devices.yml` |
| an open mock test: no other round replaces it, and it counts once with two tabs | `web/src/test/app.test.tsx`: "an open mock test", "a test finished in another tab", "a test that another tab already closed", "a mock test whose time ran out" |
| a reload keeps the score review; a mock test is dropped only after a second question; another round asks first when the open practice round has answers | `tests/e2e/us-02-navigation.sh` |
| a small phone: both cards give their text 60 % of the width at 320, 360 and 390 px; the whole finish box is on a 360x640 screen | `tests/e2e/us-02-navigation.sh` |
| a failed browser check saves a picture, the address, the messages, each Back press and what stood in the way of a click, and keeps the first error; after a time limit it also says whether the page and a new blank tab still answer; the comfort check saves 8 records at most, and a view that does not open fails it; once a browser check script has started, the lines it prints show file names, not folders; a failure to load it (a missing package, a bad import, a syntax error) still prints the full path (records on disk keep full paths: they are gitignored and stay on this machine, and CI uploads them from a failed job) | `tests/e2e/us-02-record.sh`; CI keeps the record of a failed job for 5 days (`.github/workflows/devices.yml`) |
| mock test: 20 questions, 45 minutes, 15 to pass, no hints until the end, then explanations for all answers with misses first | `web/src/test/app.test.tsx`: "a full mock test" |
| practice results: explain each question once, even after a perfect round or a retry. The first try counts. | `web/src/test/app.test.tsx`: "a perfect practice round", "a right retry stays a miss" |
| Mark a correct guess for Today, undo a retry mark and protect newer answers. Keep the point and show no hints in a mock. | `web/src/test/core.test.ts`: "a guess" and `web/src/test/app.test.tsx`: "a practice guess", "a full mock test", "changing a mock answer", "a right retry", "a saved result" |
| At zero, score the last valid answers once, even during confirmation or when pasting an older copy. Keep each answer in study history. | `web/src/test/app.test.tsx`: "the timer warns", "deadline rejects late answers", "expiry wins over confirmation", "sync stale copy before local timeout review", "sync a new revision" |
| spaced review: a right answer comes back later, a miss comes back tomorrow | `web/src/test/core.test.ts`: "a right answer comes back later" |
| readiness: the estimate starts at guessing, and "ready" needs all three signs | `web/src/test/core.test.ts`: "the estimate starts at guessing" |
| day plan: every question is met before the test day | `web/src/test/core.test.ts`: "the plan meets every question" |
| 30-day window: the start day counts, and a day outside is refused | `web/src/test/core.test.ts`: "the window is 30 days"; `app.test.tsx`: "the dates" |
| test-day list: the ticks stay after a reload | `web/src/test/app.test.tsx`: "test-day ticks" |
| Switch devices in either direction. Resume practice or a timed mock with the same question, choices, guesses and deadline. Keep both histories, protect an open round and count a finished mock once. | `web/src/test/app.test.tsx` tests starting with "sync" |
| After a mock times out, keep a later practice answer and its review date whether I sync before or after opening the score. | `web/src/test/app.test.tsx`: "sync later practice before or after seeing the score" |
| Keep the score and review together when two copies disagree. Retire the superseded round on receipt of a newer score without answers. Preserve the review date after two further answers. | `web/src/test/app.test.tsx`: "sync completed mock", "equal revision" and `web/src/test/core.test.ts`: "sync corrected mock" |
| On timeout, use the latest answer saved by another tab. If storage becomes unavailable, show the result with a warning. Respect deletions. | `web/src/test/app.test.tsx`: "stale tab timeout revision", "storage permission lost at timeout", "delete in one tab" |
| Retire a superseded result in other open tabs. When two copies tie, credit only the answers in the retained review. | `web/src/test/app.test.tsx`: "sync retires a superseded score", "equal revision and score with different blanks" |
| When the retained mock has a blank, schedule that question using its practice answers alone. | `web/src/test/core.test.ts`: "a tied blank" |
| Import an older progress file. A wrong file changes nothing. | `web/src/test/app.test.tsx` test starting with "a progress file" |
| my place: office questions are only for people there; each uncovered office is named with a link, and "ready" says so | `web/src/test/app.test.tsx`: "the place decides", "13 places", "no place chosen", "ready is never claimed"; `core.test.ts`: "local office holders", "missing-office line"; `app.test.tsx`: "Premier gap line"; `gaps.test.ts` |
| listen: one address adds the official audio book to a podcast app, and every file is on canada.ca | `web/src/test/app.test.tsx`: "the audio book"; `node scripts/make-feed.mjs --check --live` |
| private: progress is only in local storage, is never sent, and Delete removes it; the anonymous counts hold nothing else and stop on "no"; two broken copies of the counts fail the check | `tests/e2e/us-02-private.sh`; `web/src/test/app.test.tsx`: "delete my data" |
| error: storage is blocked, and the app says that it does not save | `web/src/test/app.test.tsx`: "blocked storage" |
| error: the page cannot build and the command says why | `tests/e2e/us-02-no-pnpm.sh` |

## US-03: Track paperwork privately

- **As** an applicant, **I want** my dates and documents sealed, **so that** agents and the web never get them.
- **Metric**: private tracker values printed to an agent. **Target**: 0.

| Case | Test |
|---|---|
| happy: steps, marks, sealed files, ID numbers hidden | `tests/e2e/us-03-paperwork.sh` |
| error: an agent cannot read or type private values | `tests/e2e/us-03-agent-refused.sh` |
| other paperwork: passport, PR card and changes after citizenship have steps | `engine/tests/app.rs`: `list_shows_every_process_and_short_names_work` |
| guided application: a good example passes, and each seeded mistake is found | `engine/tests/citizenship.rs`: `passes_the_synthetic_example`, `catches_each_seeded_defect` |
| adopt: old sealed files are copied exactly, and the old ones stay | `engine/tests/app.rs`: `adopt_copy_is_exact_keeps_the_source_and_refuses_an_existing_target` |
| error: adopt refuses an agent, a link, and a folder other people use | `engine/tests/app.rs`: tests that start with `adopt_` |
| error: a changed or swapped sealed file is refused | `engine/tests/paperwork.rs`: `a_tampered_or_swapped_file_is_refused` |

## US-05: Follow a paperwork checklist on the web

- **As** anyone with Canadian paperwork, **I want** a checklist that needs no install, **so that** I miss no step.
- **Metric**: steps with no official source. **Target**: 0.

| Case | Test |
|---|---|
| happy: a tick stays after a reload, and the next step moves on | `web/src/test/app.test.tsx`: "a paperwork step" |
| alternate: only the steps of the chosen way to apply show and count | `web/src/test/app.test.tsx`: "shows one way to apply" |
| every checklist opens and shows its sources | `web/src/test/app.test.tsx`: "every guide opens" |

## US-04: Trust the facts

- **As** a learner or applicant, **I want** each fact tied to an official source, **so that** I can rely on it.
- **Metric**: quotes or process facts that fail their check. **Target**: 0.

| Case | Test |
|---|---|
| happy: quotes, processes, web copy and action list agree | `tests/e2e/us-04-facts.sh` |
| error: a made-up quote, a wrong or old office holder, a wrong first name, office or place, a wrong party, a late-list office with no second page, or a chapter with no question is reported | `tests/e2e/us-04-bad-quote.sh` |
| error: a page with "former Premier NAME" or "ex-Premier NAME" fails; a listed possible sign close to the name makes the question NOT CHECKED with a warning; a wording outside the list can pass | `tests/e2e/us-04-left-holder.sh` |
| error: with no network nothing passes, and a process with no source fails | `tests/e2e/us-04-fail-closed.sh` |
| error: an old question on a refused page is a warning; a new or changed one, more than 20, no network, a dead page or a missing quote fails; one odd answer is asked again and passes; a robot's waiting page is a refusal; on a push to `main`, up to 20 refused rows that the pull request read do not fail | `tests/e2e/us-04-unreachable.sh` |
| error: the audio check waits and tries again; a refusal stops a pull request only for a new or changed chapter; a missing file always fails | `tests/e2e/us-04-audio.sh` |
| error: an address that a website sent is printed without its query or fragment, and every digit of website and network text is masked, so a bot check cannot put this computer's IP address in a log | `tests/e2e/us-04-redirect-address.sh` |
| error: the weekly run runs every step and story file and then fails | `tests/e2e/us-04-weekly.sh` |
| error: only a push run of this repository's `main` can be the base of the checks, and only a passed `gate` of the merged pull request can vouch for a refused row | `tests/e2e/us-04-green-main.sh` |
| error: a new or changed item still fails after a slip in the check, after 8 minutes, or when it is on `main` already | `tests/e2e/us-04-broken-copies.sh` |
