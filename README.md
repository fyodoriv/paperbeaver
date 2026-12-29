# loonleaf

A private helper for Canadian paperwork, on your own Mac.
It trains you for the citizenship test and keeps your application dates and documents sealed.

Start with your coding agent (Claude Code or another). Copy this:

```text
Set up loonleaf from https://github.com/fyodoriv/loonleaf: follow INSTALL.md (it runs scripts/setup.sh), then run /loonleaf and tell me what needs me now.
```

No agent? Use the shell:

```bash
git clone https://github.com/fyodoriv/loonleaf && cd loonleaf && scripts/setup.sh && bin/loonleaf
```

The repo is private: you need access to clone it. Docs map: [docs/README.md](docs/README.md).

## Use cases

- **Pass the citizenship test.** Practice daily, take timed mock tests, follow the test-day list.
- **Study on your phone.** Ask your agent to publish the same page as a private claude.ai page.
- **See what is left.** Steps for citizenship, a first passport, after citizenship and PR card renewal.
- **Check your days in Canada** without telling an agent your dates.
- **Fill in the citizenship application** screen by screen, with checks before each Next.

## Features

- **Exam trainer.** `bin/loonleaf` opens one HTML file. No server. Views: Today, Practice, Test day, Guides.
  It has 313 practice questions: 304 quote the official guide, and 9 about office holders quote an official page.
  Mock tests, spaced review, a score estimate and a day plan.
- **Sealed tracker.** `bin/loonleaf list`. Every fact cites an official page.
  Dates, trips and scans are encrypted; only you enter them.
- **Guided application.** `bin/loonleaf citizenship <verb>`. Read the
  [privacy trade-off](docs/privacy.md#the-guided-application) first: your agent sees your answers.
- **Agent access.** `bin/loonleaf actions --json` lists every action.

These are practice questions, not the real ones. Nothing here is legal advice.

## Settings

One setting: `data`, the folder with your sealed files (default: `private/` in the repo).

```bash
bin/loonleaf config
```

```bash
bin/loonleaf config set data /full/path/to/folder
```

## More

- [Install](INSTALL.md)
- [How to use the tracker](docs/paperwork.md)
- [Threat model](docs/threat-model.md)
- [Report problems and ideas](CONTRIBUTING.md#report-problems-and-ideas)
- Agents start at [AGENTS.md](AGENTS.md).
