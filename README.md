# paperbeaver

Free practice for the Canadian citizenship test, and step-by-step checklists for Canadian paperwork.
One web page does both. It has no account, no ads and no tracking.

**Start here: <https://fyodoriv.github.io/paperbeaver/>** (phone or computer, nothing to install)

On a Mac, paperbeaver can also keep your application dates and documents sealed on your own computer.

Start with your coding agent (Claude Code or another). Copy this:

```text
Set up paperbeaver from https://github.com/fyodoriv/paperbeaver: follow INSTALL.md (it runs scripts/setup.sh), then run /paperbeaver and tell me what needs me now.
```

No agent? Use the shell:

```bash
git clone https://github.com/fyodoriv/paperbeaver && cd paperbeaver && scripts/setup.sh && bin/paperbeaver
```

Docs map: [docs/README.md](docs/README.md).

## Use cases

- **Pass the citizenship test.** Practice daily, take timed mock tests, follow the test-day list.
- **Do the paperwork in order.** Tick each step for citizenship, a first passport, the changes after
  citizenship, and PR card renewal. Each step links the official page.
- **Study on two devices.** Save your progress as a file on one and add it on the other.
- **Share it.** Send anyone the link above. No internet later? `web/dist/index.html` is one file that
  opens in a browser.
- **Check your days in Canada** without telling an agent your dates.
- **Fill in the citizenship application** screen by screen, with checks before each Next.

## Features

- **Exam trainer.** `bin/paperbeaver` opens one HTML file. No server. Views: Today, Practice, Test day, Paperwork.
  It has 313 practice questions: 304 quote the official guide, and 9 about office holders quote an official page.
  Mock tests, spaced review, a score estimate and a day plan.
- **Your place.** Say where you live, and it asks who holds office there. Local questions cover Ontario
  and Toronto today. Everyone gets the questions about all of Canada.
- **Sealed tracker.** `bin/paperbeaver list`. Every fact cites an official page.
  Dates, trips and scans are encrypted; only you enter them.
- **Guided application.** `bin/paperbeaver citizenship <verb>`. Read the
  [privacy trade-off](docs/privacy.md#the-guided-application) first: your agent sees your answers.
- **Agent access.** `bin/paperbeaver actions --json` lists every action.

These are practice questions, not the real ones. paperbeaver is not from the Government of Canada, and
nothing here is legal advice. Quotes are copied from the official study guide, *Discover Canada: The
Rights and Responsibilities of Citizenship*, by Immigration, Refugees and Citizenship Canada (IRCC).
They are not an official version, and IRCC did not review or endorse this app.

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
- [License](LICENSE): PolyForm Noncommercial 1.0.0. Free to use, change and share, not to sell.
- Agents start at [AGENTS.md](AGENTS.md).
