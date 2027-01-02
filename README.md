<p align="center"><img src="web/public/icon.svg" width="112" alt=""></p>

# paperbeaver

Free practice for the Canadian citizenship test, and step-by-step checklists for Canadian paperwork.
No account, no ads, no cookies.

**Private:** your answers, dates and ticks are saved only in your browser's local storage. The page
sends them nowhere. You can copy them yourself or delete the local copy. The website counts visits and finished rounds with no
name and no ID, and a switch turns that off. [How it works](docs/privacy.md).

**[Open paperbeaver](https://fyodoriv.github.io/paperbeaver/)**: phone or computer, nothing to install.

To keep it on your phone, open the link, then **Share** and **Add to Home Screen** (iPhone), or the
menu and **Add to home screen** (Android). On Windows, Edge and Chrome can install it as an app from their menu.

**Works on**: iPhone, iPad, Android, Windows and Mac, in a current Chrome, Edge, Firefox or Safari.
Each pull request is tested in Chrome on an Android emulator, in Edge, Chrome and Firefox on Windows,
and in WebKit, the engine of Safari.

## Mac app

It needs macOS: it uses the Keychain and Touch ID. You need this only to seal your application dates and documents on your own Mac, or to work with an
AI agent. With Claude Code or another agent, say:

```text
Set up paperbeaver from https://github.com/fyodoriv/paperbeaver: follow INSTALL.md (it runs scripts/setup.sh), then run /paperbeaver and tell me what needs me now.
```

Or run one line. It is safe to run again, and it also updates:

```bash
[ -d ~/paperbeaver ] || git clone https://github.com/fyodoriv/paperbeaver ~/paperbeaver; cd ~/paperbeaver && git pull --ff-only && scripts/setup.sh && bin/paperbeaver
```

**Agents are tested.** On 22 cases about the safety rules and skills, 5 runs each, Claude Sonnet passed
20 cases every run, Haiku 18, and the local model qwen3:14b 6 (one of its 6 passes a rule that code cannot
check: propose only one step): [results](evals/README.md#results).

[How AI agents built this, and how code checks them](docs/how-agents-built-this.md), with what failed.

Docs map: [docs/README.md](docs/README.md).

## Use cases

- **Pass the citizenship test.** Practice daily, take timed mock tests, follow the test-day list.
- **Listen to the official book.** In the app, **Listen to the book** gives an address for your podcast app, or plays in the browser.
  Or say "listen to the citizenship book" to your agent.
- **Do the paperwork in order.** Tick each step for citizenship, a first passport, the changes after
  citizenship, and PR card renewal. Each step links the official page.
- **Study on two devices.** Open **Sync devices** to [continue the same round](#switch-between-iphone-and-mac).
- **Share it.** Send anyone the link above. No internet later? `web/dist/index.html` is one file that
  opens in a browser.
- **Check your days in Canada** without telling an agent your dates.
- **Fill in the citizenship application** screen by screen, with checks before each Next.

## Switch between iPhone and Mac

Use Safari on one device at a time. Each switch takes two steps.

1. Open **Sync devices** near the bottom of **Today**, below the question or on the results page.
   Tap **Copy session**.
2. On your other device, open [Paperbeaver](https://fyodoriv.github.io/paperbeaver/) in Safari.
   Choose **Sync devices** → **Paste session** right away. Allow Paste if Safari asks.

Repeat in the other direction to bring the latest answers back. This is a manual transfer.
For [Universal Clipboard](https://support.apple.com/en-us/102430), keep both devices nearby,
signed in to the same Apple Account, with Wi-Fi, Bluetooth and Handoff on.
You can also save a file to iCloud Drive and choose **Add a progress file** on the other device.

The app merges study history, guesses, scores, dates, place and checklist ticks. The latest change
to each question or setting wins. Keep the copy private. It contains no documents or application answers.
If a different round is open, finish or stop it first. Use automatic time on both devices.
A mock keeps its original deadline, even while you switch. A late return shows the score.
If the other device has already moved on to practice, its copy may contain only the score.
Look under **Your last mock tests** on Today. An older copy cannot reopen that finished test.

## Features

- **Exam trainer.** `bin/paperbeaver` opens one HTML file. No server. Views: Today, Practice, Test day, Paperwork.
  It has 341 practice questions: 304 quote the official guide, and 37 about office holders quote an official page.
  Each new topic round shuffles its questions. Every attempt shuffles the choices, including
  True and False. **Continue** keeps the same order, even after a reload or a device switch.
  In a timed mock, use **Flag for review** and the numbered list to revisit a question.
  You can skip a question, change an answer and check for blanks before finishing.
  The clock keeps running. At zero, the mock scores the answers you chose before time ran out.
  You can use the number keys to answer. Release the key before choosing another answer.
  After a mock test or practice round, review why each answer is right, even if you guessed.
  Tap **I guessed** after choosing a mock answer, after a correct practice answer or in the results.
  A correct guess keeps its point and returns in **Today**. Tap again to undo.
  Answer it without marking it next time and it comes back tomorrow.
  Choose **Keep studying** there or after finishing **Today**. Each round gives you up to 20
  questions you haven't answered yet. Once you've tried them all, review weaker and older answers.
  If reviews are due, **New questions only** lets you save those reviews for later.
- **Your place.** Say where you live, and it asks who holds office there. All 13 provinces and territories, and Toronto, have local questions.
  Some offices are not covered yet. The app names each one for your place, says why, and links an official page. Everyone gets the questions about all of Canada.
- **Sealed tracker.** `bin/paperbeaver list`. Every fact cites an official page.
  Dates, trips and scans are encrypted; only you enter them.
- **Guided application.** `bin/paperbeaver citizenship <verb>`. Read the
  [privacy trade-off](docs/privacy.md#the-guided-application) first: your agent sees your answers.
- **Agent access.** `bin/paperbeaver actions --json` lists every action.

## About paperbeaver

**Independent practice only.** Immigration, Refugees and Citizenship Canada (IRCC) does not produce,
review or endorse paperbeaver. The mock takes inspiration from IRCC’s
[public test description](https://www.canada.ca/en/immigration-refugees-citizenship/services/canadian-citizenship/test/study.html).
It uses the published question types, timing and pass mark. We designed the interface, flags and
review tools ourselves. Do not assume those controls will be available on test day.

**Test confidentiality.** We do not copy or reconstruct any part of the real test, including its
questions, answers, screens or code. We do not solicit or use feedback from real test sessions.
Sharing confidential test material here is prohibited. This includes screenshots, recordings,
notes and anything recalled from memory. Report issues with paperbeaver using public sources only.

**IRCC test rules.** Close paperbeaver before the real test. Follow your invitation and the terms
you accept. Work alone. IRCC’s [online test instructions](https://www.canada.ca/en/immigration-refugees-citizenship/services/canadian-citizenship/test/online.html)
say “Don’t look at any study materials.” They also prohibit using other devices during the test.

**Copyright and attribution.** Our practice questions are based on public information. The guide
excerpts are copies from IRCC’s [*Discover Canada: The Rights and Responsibilities of Citizenship*](https://www.canada.ca/en/immigration-refugees-citizenship/corporate/publications-manuals/discover-canada/read-online.html).
Questions about office holders link to public sources. Canada’s *Copyright Act* covers
[reproduction rights in section 3](https://laws-lois.justice.gc.ca/eng/acts/C-42/section-3.html)
and [infringement in section 27](https://laws-lois.justice.gc.ca/eng/acts/C-42/section-27.html).
The [Canada.ca terms](https://www.canada.ca/en/transparency/terms.html) set conditions for
non-commercial reproduction, attribution and accuracy. Public access does not grant permission
for every use. Third-party rights and separate terms can apply. We use our own branding and
exclude the Canada wordmark, federal flag symbol and Arms of Canada.

Use the official guide first. See [IRCC’s notice about third-party study tools](https://www.canada.ca/en/immigration-refugees-citizenship/corporate/publications-manuals/discover-canada/read-online/notice.html).
These sources were checked on 2027-01-02. This app provides no legal advice.

## Settings

One setting: `data`, the folder with your sealed files (default: `private/` in the repo).

```bash
bin/paperbeaver config
```

```bash
bin/paperbeaver config set data /full/path/to/folder
```

## More

- [Install](INSTALL.md)
- [How to use the tracker](docs/paperwork.md)
- [Threat model](docs/threat-model.md)
- [Report problems and ideas](CONTRIBUTING.md#report-problems-and-ideas)
- [Contributing](CONTRIBUTING.md), [code of conduct](CODE_OF_CONDUCT.md), [security](SECURITY.md)
- [License](LICENSE): PolyForm Noncommercial 1.0.0. Free to use, change and share for
  noncommercial purposes. Commercial use needs a separate licence.
- Agents start at [AGENTS.md](AGENTS.md).
