# Install

For an agent or a person. Run every command from the repo root.

Only want the practice test or the checklists? Open <https://fyodoriv.github.io/paperbeaver/>.
There is nothing to install, and you need no Node.

## You need

- macOS. The sealed tracker uses the Keychain and Touch ID.
- [Homebrew](https://brew.sh), which installs what is missing: Node, pnpm, `jq`, Rust.
- Node `^20.19.0` or `>=22.12.0` to build the web page on your Mac. With an older Node, setup says so,
  builds the tracker only, and points you to the website. `bin/paperbeaver` then opens the page built
  before, if there is one. To run the unit tests you need `^22.22.2`, `^24.15.0` or `>=26`.
- Swift for the Touch ID check: `xcode-select --install`.
- Google Chrome, or your default browser.

## Install or update

```bash
[ -d ~/paperbeaver ] || git clone https://github.com/fyodoriv/paperbeaver ~/paperbeaver; cd ~/paperbeaver && git pull --ff-only && scripts/setup.sh && bin/paperbeaver
```

It gets the code, installs missing tools, builds the app, links the `paperbeaver` command and runs
the health check. Fix each `FAIL` line, then run it again. The first build takes a minute or two.

Check the tracker with `bin/paperbeaver list` and `bin/paperbeaver doctor`. Expect only `ok` lines.

For agents: `agentbrew sync` adds the `/paperbeaver` command and the skills from `Agentfile.yaml`.
Without agentbrew, follow `commands/paperbeaver.md`.

## Bring sealed files from an older app

Only you can do this. An agent cannot.

1. Point at the old data folder, the one that holds `paperwork/`:
   `bin/paperbeaver config set data /full/path/to/old/folder`
2. In your own Terminal: `bin/paperbeaver adopt`. It asks for Touch ID.
   It copies the sealed files into `private/`, compares every byte, and resets `data`.
3. Check with `bin/paperbeaver list`. The old folder stays. Delete it yourself.

The encryption key is copied once to the `paperbeaver` Keychain item. The old item stays.

## Remove

Delete the folder and `~/.local/bin/paperbeaver`. **Your sealed files are in `private/` in that
folder**, or in the folder you set with `config set data`. Copy them first if you want to keep them. The key stays in your Keychain as `paperbeaver`.
