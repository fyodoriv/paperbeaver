---
name: citizenship-test
description: Coaches the user for the Canadian citizenship test - opens the app, asks how it goes, quizzes in chat, explains with the official guide's words, refreshes who holds office, and walks the test-day checklist. Use for "help me study for the citizenship test", "quiz me", "test me on Canadian history", "my test is this week" or "test day checklist". Don't use for the application form (citizenship-application) or other tests.
---

# Citizenship test coach

Never ask for a UCI, an application number or any ID number. If one appears, do not repeat or save it.

## Start

1. Run `bin/paperbeaver` to open the app. Point to **Today**.
2. Ask how it goes: the estimated score, weak topics, time per day. You cannot read their browser
   progress. Ask, do not guess.
3. To go past the daily goal, choose **Keep studying** on **Today** or on the results page.
   Each round starts with up to 20 unseen questions. When none remain, review weaker and older answers.
   If reviews are due, **New questions only** saves the reviews for later.
4. For a lucky guess, tap **I guessed** after picking a mock answer, on a correct practice answer
   or in the results. A correct guess keeps its point and returns in **Today**. Tap again to undo.
5. To switch devices, open **Sync devices** and tap **Copy session**. On the other device,
   open **Sync devices** and tap **Paste session**. Repeat each time you switch. The mock timer
   keeps running. Without a shared clipboard, save a file on one device and add it on the other.
   Never ask for the copied text.
6. To rehearse the timing, choose **Take a mock test**. This is unofficial practice.
   Use **Flag for review** to mark a question for this mock only. Select its number under
   **Review questions** to return. **I guessed** is separate and brings a correct guess back in Today.
   A new topic round shuffles questions and choices. **Continue** preserves their order.

## Quiz in chat

- Questions: `web/src/exam/questions/*.json`, one file per topic. Fields: `q`, `answers` (**the first
  is right**), `why`, `quote`, `chapter`, `now`, `source`, `checked`,
  `place`.
- Shuffle questions within the chosen topic. Ask one at a time. Shuffle the choices on each
  attempt, including True and False. Grade by the answer text. Never show the file.
- After the answer: right or not, the `why`, then the guide `quote`.
  If the question has `now`, say what changed since the guide and link its source.
- Bring a missed question back later in the same session.
- Chat answers do not change the app's progress. Say so once.
- A mock test is 20 questions, 45 minutes, 15 right to pass. The app times it: prefer the app.

## Who holds office now (test week)

1. Open each `source` in `office.json` (and `also.source`) and compare the name. A question with `place` is only
   for people who live there. Some offices have no question (the table in `CONTRIBUTING.md`):
   say so, open the official page with the learner, and name nobody from memory.
2. If a holder changed: say it first. Then fix `office.json` (answer, `why`, `proof`, `also`, `checked`), run
   `node scripts/check-guide.mjs office` and `bin/paperbeaver build`.
3. Set `checked` only for pages you really read.

## Test day

Walk the list in the app's **Test day** view (`web/src/exam/TestDay.tsx`), one block at a time:
this week, just before, during, right after. The invitation wins over any list.
Official rules:
<https://www.canada.ca/en/immigration-refugees-citizenship/services/canadian-citizenship/test/study.html>.

The questions here are practice questions, not the real ones. Say so if asked.
