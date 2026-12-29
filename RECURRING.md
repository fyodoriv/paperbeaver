# Recurring tasks

Work on a cadence. When one fires, do it and bump its `**Last-fired**:` date in the same commit.
Follow-ups go to [GitHub issues](https://github.com/fyodoriv/paperbeaver/issues).

## P1

- [ ] Speed review: make the slowest step faster
  - **ID**: weekly-speed-review
  - **Cadence**: weekly
  - **Details**: Run `scripts/metrics.sh`. File one issue for the biggest win.

- [ ] Health and facts checkup
  - **ID**: weekly-checkup
  - **Cadence**: weekly
  - **Details**: Run `scripts/checkup.sh`, `bin/paperbeaver sources --live`, and
    `node scripts/check-guide.mjs --refresh`. A broken story or a changed fact is a P0 issue.

## P2

- [ ] Prior art and kill criteria review
  - **ID**: quarterly-vision-review
  - **Cadence**: quarterly
  - **Details**: Re-check `docs/VISION.md`, its dates and its prior art table.
