---
name: listen
description: Sets up the official Discover Canada audio book on the person's phone or computer as a podcast, for the Canadian citizenship test. Use for "listen to the citizenship book", "audio book for the test", "Discover Canada audio" or "study while I walk". Don't use for quizzes (citizenship-test) or other podcasts.
---

# Listen to the citizenship book

The feed is `https://fyodoriv.github.io/paperbeaver/listen.xml`: 14 chapters that play from canada.ca.
No account, no download by hand.

1. Ask only if you do not know: iPhone, or Android?
2. **On a Mac**: run `bin/paperbeaver listen`. It copies the address and opens the **Follow a show by
   URL** box, which starts empty. The person pastes and presses **Follow**.
   With the same Apple account and **Sync Library** on, the show also appears on their iPhone.
3. **iPhone**: copy the address (it is also in <https://fyodoriv.github.io/paperbeaver/>, **Listen to
   the book**). In Podcasts: **Library**, the **…** button, **Follow a Show by URL**, paste, **Follow**.
4. **Android**: in a podcast app, add a show by its address and paste the feed address.
5. For offline use: in the show, download the episodes on Wi-Fi first. All chapters are about 210 MB.

Say this once: the recording is from 2017 or earlier. For who holds office now, trust the app's questions.

Nothing plays? Run `node scripts/make-feed.mjs --live`. It says which file canada.ca moved.
Do not claim that it works on the phone. Ask the person to play one episode.
