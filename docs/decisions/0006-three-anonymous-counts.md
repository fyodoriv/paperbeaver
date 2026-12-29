# 6. Three anonymous counts on the website

- **Status**: accepted
- **Date**: 2026-12-29

## Context

Nobody could tell if the website helps anyone. The kill criteria in [VISION.md](../VISION.md) ask if
people finish mock tests, and nothing could answer. Until now the page sent nothing at all.

## Decision

- **Three counts**: a visit (at most one a day in one browser), a finished practice round, a finished
  mock test. A visit also says "first" or "again".
- **Nothing that points to a person**: no ID, no cookie, no answer, score, date, place, tick or page
  address. Each count carries a new random number.
- **On by default, with a switch** at the bottom of the page. "Do Not Track" and Global Privacy
  Control count as a no. A browser that cannot save a "no" is not counted.
- **PostHog in the European Union** receives them. It is the counter that the author's other tools use.
- **The browser enforces it**: the page's security policy allows one address, the counter.
- **Only the public website counts.** A copy of the page on a computer, the Mac app and test robots do not.

## Consequences

- The page no longer blocks every connection. A bug in the page's own code could now send more to the
  counter. `web/e2e/count.mjs` compares every sent field with the allowed list.
- PostHog sees the internet address of a request, like GitHub does. Keep "Discard client IP data" on in the
  PostHog project, so it does not store that address.
- We cannot count people, only events. "Visits a day" is close to browsers a day. A browser that clears its
  storage counts as a first visit again.
- The key can only add events, and it is public. Someone could add false ones, so treat a sudden jump with care.

## Not chosen

- **Counting nothing**: then the project has no way to know when to stop.
- **An ID saved in the browser**: better numbers, but it follows a person.
- **PostHog's own script**: it is large, sets an ID and records more than three counts.
