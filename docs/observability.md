# Observability

See what broke and how fast it is, without reading user data.

## Logs

The Mac app writes **no** log or event and sends no telemetry. That is on purpose
([threat-model.md](threat-model.md), T3).

The public website sends three anonymous counts to PostHog: `paperbeaver.visit`,
`paperbeaver.practice` and `paperbeaver.mock` ([privacy.md](privacy.md#what-the-website-counts)).
Read them in the PostHog project: count events, not users, because each event has a new number.

The only log is the gate's: `.metrics/events.jsonl`, never committed.

| Event | When | Fields |
|---|---|---|
| `check.step` | each step of `scripts/check.sh` | `ts`, `name`, `seconds`, `ok`, `cached` |

## Errors

- The engine prints one line to stderr and exits 2.
- No external error reporting.
- A failing `tests/e2e/us-NN-*.sh` names the broken story. Fix it before new work.

## Metrics

| Metric | Goal | Pivot | Command |
|---|---|---|---|
| Pass on the first try ([VISION.md](VISION.md)) | yes | a "ready" learner fails: remove the estimate | ask the learner |
| Finished mock tests in 28 days | 20 by 2027-06-30 | 0 in 60 days: archive | PostHog, event `paperbeaver.mock` |
| Guide and official-page quote problems | 0 | any | `node scripts/check-guide.mjs` |
| Clone to a passing doctor (US-01) | under 5 minutes | 2x | `time E2E_COLD=1 bash tests/e2e/us-01-setup.sh` |
| Private values printed to an agent (US-03) | 0 | any | `bash tests/e2e/us-03-agent-refused.sh` |
| Changed official pages | 0 | unfixed for 30 days | `bin/paperbeaver sources --live` |
| Comfort problems on the page | 0 | any | `node web/e2e/comfort.mjs` |
| Gate time | under 120 s | 2x | `scripts/metrics.sh` |
| Cost per run | none: no paid service | any paid call | none |

## Health check

- `scripts/doctor.sh`: tools and folders. One `ok` or `FAIL` line each, with the fix.
- `bin/paperbeaver doctor`: the sealed folder (modes, links, key, leftovers).

## Checkup and caching

`scripts/checkup.sh` is the repo-wide check. `scripts/check.sh` skips a step that passed while the
repo's inputs are unchanged. `NO_CACHE=1` reruns all, for example after a tool upgrade.

## Speed review

Each week ([RECURRING.md](../RECURRING.md)), run `scripts/metrics.sh`. File an issue for a slow step.
