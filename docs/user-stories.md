# User stories

Each story is something a person does end to end. Each case has a test in `tests/e2e/`.
`scripts/check-docs.sh` fails when this file and the tests drift apart.
The app sends no telemetry, so the metrics below are read by the person or by the gate.

## US-01: Set up

- **As** a new user or agent, **I want** one setup command, **so that** I can start in minutes.
- **Metric**: minutes from clone to a passing `scripts/doctor.sh`. **Target**: under 5.

| Case | Test |
|---|---|
| happy | `tests/e2e/us-01-setup.sh` |
| error: a tool is missing and the doctor says how to fix it | `tests/e2e/us-01-missing-tool.sh` |

## US-02: Study for the citizenship test

- **As** a learner, **I want** to practice and take timed mock tests on one page, **so that** I pass on the first try.
- **Metric**: pass on the first try. **Target**: yes. Guard: 0 problems from the comfort check.

| Case | Test |
|---|---|
| happy: every view works on phone and desktop | `tests/e2e/us-02-study.sh` |
| error: the page cannot build and the command says why | `tests/e2e/us-02-no-pnpm.sh` |

## US-03: Track paperwork privately

- **As** an applicant, **I want** my dates and documents sealed, **so that** agents and the web never get them.
- **Metric**: private tracker values printed to an agent. **Target**: 0.

| Case | Test |
|---|---|
| happy: steps, marks, sealed files, ID numbers hidden | `tests/e2e/us-03-paperwork.sh` |
| error: an agent cannot read or type private values | `tests/e2e/us-03-agent-refused.sh` |

## US-04: Trust the facts

- **As** a learner or applicant, **I want** each fact tied to an official source, **so that** I can rely on it.
- **Metric**: guide quotes or process facts that fail their check. **Target**: 0.

| Case | Test |
|---|---|
| happy: quotes, processes, web copy and action list agree | `tests/e2e/us-04-facts.sh` |
| error: a made-up quote is reported | `tests/e2e/us-04-bad-quote.sh` |
