# Install

For an agent or a person. Run every command from the repo root.

## You need

- macOS. The sealed tracker uses the Keychain and Touch ID.
- [Rust](https://rustup.rs), Node, pnpm, `jq`, `git`, `curl`.
- Swift for the Touch ID check: `xcode-select --install`.
- Google Chrome, or your default browser.

## Steps

1. Get the code: `git clone https://github.com/fyodoriv/paperbeaver && cd paperbeaver`
2. Set up: `scripts/setup.sh`. It ends with `scripts/doctor.sh`. Fix each `FAIL` line.
3. Build the engine and the page: `bin/paperbeaver build`. The first build takes a minute or two.
4. Check the tracker: `bin/paperbeaver list` and `bin/paperbeaver doctor`. Expect only `ok` lines from the doctor.
5. Open the app: `bin/paperbeaver`.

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
