# Security

paperbeaver can hold passport scans, trips and ID numbers, sealed on the user's own Mac. The code is
public. That data never is.

## Report a vulnerability

Use the private form: <https://github.com/fyodoriv/paperbeaver/security/advisories/new>.
Do not open a public issue, and do not attach real documents. One person maintains this project in
spare time, so expect a first answer within a week or two.

## What gets fixes

Only the latest `main` and the website. Update with `git pull` and `scripts/setup.sh`.

## What to report

- A way to read sealed files, the key or an ID number without the owner.
- Personal data in the repo, a log or a page.
- The website sending anything beyond the [three anonymous counts](docs/privacy.md), or running code from a progress file.

Known limits are in [docs/threat-model.md](docs/threat-model.md).

## How the repo is protected

- Changes to `main` need a pull request and a green `gate` check. No force-push.
- GitHub scans for secrets and blocks a push that holds one. The gate runs gitleaks too.
- The check runs with a read-only token and no secrets. Only the website step can publish. Every action is pinned to a full commit.
- Dependabot opens a pull request when a dependency has a fix.
