# 4. Name, scope, dates, and facts newer than the guide

- **Status**: accepted
- **Date**: 2026-12-29

## Context

The owner asked for one app for all kinds of paperwork, with a unique name that fits Canada, and
for the best citizenship exam app. The official guide is from 2012. Some of its facts are old, and
it names no current office holder.

## Decision

- **Name**: paperbeaver. The beaver is a national symbol of Canada and a hard worker; paper is what it works
  on. The owner picked it over the first name, which nobody could guess. A quick look found no app
  with this name; it was not a trademark check.
- **Scope**: any government paperwork of a person in Canada. Each process is one JSON file or one
  Rust module. It starts with citizenship, the passport, changes after citizenship, and the PR card.
- **The owner's dates** live in three private places, never in this repo: the sealed tracker, the
  owner's reminders app, and the exam page's own saved plan.
- **Questions** quote the official guide.
- **Exception**: a fact newer than the guide quotes its own official page. This covers the office
  holders and each "Changed since the guide" note. The learner sees the day it was checked.
- `scripts/check-guide.mjs` reads those pages again after 7 days. An office holder checked more
  than 90 days ago fails. With no network and no saved page, the check fails.
- A saved page that lacks a quote is asked again, so one bad network (a login page) does not fail
  later runs. If the site then refuses or is silent, the saved page and its failure stay.
- A missing page (404 or 410) or a missing quote always fails. A site that refuses (403, 429, 5xx)
  or does not answer is tried 3 times, then not asked again in that run. Its pages are listed as
  `NOT CHECKED`, and a refused page is never counted as checked.
- A page that answers (HTTP 200) without a fact, or with no words, is asked 2 more times, after 5
  and 10 seconds. This adds 60 seconds a run at most, all such pages together. A fact that no try
  holds still fails, also when the later tries are refused or silent. The message gives the address,
  the fact, the number of tries, and the size, title and final address of the last answer, once for
  each page. A site that answered with such a page is not treated as silent.
- A robot check can answer 200 with a waiting page. That is a refusal, not a wrong answer: tried 3
  times, then `NOT CHECKED`. It counts only when the whole page title is on a short list in
  `scripts/check-guide.mjs` and a fact is missing. Today the list has one title, "One moment,
  please...". Words in the body never count. A wrong page seen earlier in the run stays a problem.
  We never try to pass the robot check.
- `NOT CHECKED` is a warning. It fails the run when a question there is new or changed against the
  base, when more than 20 questions were not checked, when no site answered (up to 3 other
  sites are asked before it says so), and in the weekly run.
  A newer `checked` date is a change too: it says that someone looked at the page.
- One exception, only on a push to `main`: the pull request already read the row. CI takes the last
  commit of the merged pull request that made the pushed commit, when its newest `gate` check from
  GitHub Actions passed (`scripts/proven-head.sh`). A refused row with the same claim there does not
  fail the run. The run prints `NOT CHECKED NOW, read in the pull request`, as a warning. The row
  still counts in the limit of 20. No pull request, another claim, a gate that did not pass, or a
  lookup error: the run fails as before. A wrong answer, a dead page, no network and the weekly run
  are never excused.
- Limit of this proof: a pull request run that cannot find the last green commit compares with its
  own base. Rows that were already on a red `main` can then pass its gate without being read.
- The audio check (`scripts/make-feed.mjs --live`) follows the same rule for a site that refuses or
  is silent, with no limit of 20. It has no waiting-page list and no pull request proof. Its last line says how many checks were not done. Both checks share
  `scripts/download.mjs`. The weekly run runs every step of the gate and every story file, and then
  fails; a pull request gate stops at the first failure.
- In CI the base is the last commit of a push to this repository's `main` that passed
  (`scripts/last-green-main.jq`; a fork's run does not count), so a bad item that reached `main`
  does not look old. The guide check stops after 8 minutes, and that is a failure.
- `tests/e2e/us-04-broken-copies.sh` breaks the check on purpose, one named mistake at a time
  (`tests/e2e/broken-copies.mjs`), and each mistake must be caught.

- An office proof says three things, on each page of the question: the whole name of the person or
  party (initials may stand between), the office, and the place. A last name alone does not count.
- A legislature's own site counts as the place, because its pages need not name the province. The
  sites are `OWN_SITES` in `scripts/check-guide.mjs`, today `assembly.nl.ca` only. The host must
  match exactly, with or without `www`. So the Newfoundland and Labrador opposition leader is read on
  the House of Assembly's own page, and a new leader there fails the check.
- The Governor General's list and the Saskatchewan legislative library's list can be months late. A
  question that uses one names a second page (`also`), read in the same checks. Four have none yet:
  the Lieutenant Governors of Quebec and Prince Edward Island, and the opposition leaders of Nova
  Scotia and Yukon. Each run lists them as NOT CHECKED, and a new or changed one fails a pull
  request. The page tells the learner too, and sends them to the province's or territory's website.
- A page can keep the old proof line after the holder has left. The check reads wording, and free
  wording on a live page is not proof, so there are two levels. The check fails only on one form, for
  the office asked and the holder's name: "former" or "ex-" directly before them (not a possessive,
  not a longer name). A stated end of a term does not fail, because the holder can have come back.
  A listed possible sign (`SIGNS` in the check, "past" with an office, or a past date range) at
  most 80 characters from the full name, or from the surname with the office, makes the question NOT
  CHECKED with a warning, and a person looks. Lines are read together there.
- **Limit**: the check knows a listed set of wordings. A wording outside it can pass while the old
  proof line stays on the page. A longer name such as "..., Jr." or "... de Brown" can still fail.
- Every digit in website text that the checks print is "#", and control characters are spaces. Known
  limits: hex letters of an address can stay, and named entities such as `&colon;` are not decoded.
- Most other office questions have one page. The check proves that this page still says it, not that
  the page is right. The learner sees the page and the check date, with no other warning.
- Prince Edward Island and Yukon have no Premier question. The one page we found that names each as
  Premier, `canadaspremiers.ca`, answered the hosted check with 403. The province and territory pages
  we tried answered with a bot check or 403, and we do not go around that.
- Where no question covers an opposition leader, or one of those two premiers, the page links to the
  Saskatchewan Legislative Library's list, which names them. For Manitoba it links the Assembly's
  list of members, because the two lists did not agree.

## Consequences

- The gate needs the network once a week.
- A new office holder turns the gate red until someone updates the question. That is wanted.
