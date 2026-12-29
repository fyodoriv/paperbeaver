---
name: start-session
description: Starts a loonleaf session and proposes one next step. Use when the user says "start loonleaf", "what's next for my citizenship" or "let's study". Don't use for a one-line factual question.
---

# Start a session

Follow [prompts/system.md](../../prompts/system.md).

1. If `private/profile/USER.md` exists, read it. If `private/memory/MEMORY.md` exists, read it.
   Both hold preferences only. Do not open anything else in `private/`.
2. Run `bin/loonleaf list`.
3. Propose **one** next step and why: an open paperwork step, or test practice. Wait for a choice.
4. Hand over to `citizenship-test`, `paperwork` or `citizenship-application`.
5. At the end, you may save a study preference to `private/memory/MEMORY.md`. Never save a date,
   an ID number, a status or a score.
