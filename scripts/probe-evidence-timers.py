#!/usr/bin/env python3
"""Measure cleanup for one bounded run of the synthetic citizenship test."""

import os
from pathlib import Path
import signal
import subprocess
from tempfile import TemporaryDirectory
import time


PAGE_COUNT = 50
# The timer starts just after the file is written. Allow for observation and scheduling.
PAGE_DEADLINE = 3.5


def processes():
    output = subprocess.check_output(
        ["/bin/ps", "-axww", "-o", "pgid=,command="], text=True, timeout=2
    )
    return [line.split(maxsplit=1) for line in output.splitlines() if line.strip()]


def timer_groups(rows, home):
    return {
        group
        for group, command in rows
        if command.startswith("/bin/sh -c sleep ")
        and f" {home}/paperbeaver-cz-" in command
        and "/users/timer-probe-" in command
        and command.endswith("/paperwork/citizenship/evidence.html")
    }


def run(home):
    env = {**os.environ, "TMPDIR": str(home), "PAPERBEAVER_SETTINGS": str(home / "settings")}
    env.pop("PAPERBEAVER_EVIDENCE_TTL_SECS", None)
    result = subprocess.run(
        ["cargo", "test", "--manifest-path", "engine/Cargo.toml", "--test", "citizenship",
         "synthetic_reports_release_cleanup_processes", "--", "--ignored", "--exact", "--nocapture"],
        cwd=Path(__file__).resolve().parent.parent,
        env=env,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
        timeout=180,
        check=False,
    )
    sample_at = time.monotonic() + 5
    groups = timer_groups(processes(), home)
    print(result.stdout, end="")
    if result.returncode != 0:
        return result.returncode
    # Cargo exits successfully even if the exact test name matched no test.
    proof = f"Synthetic reports created: {PAGE_COUNT}; timer launch refusals: 0"
    if proof not in result.stdout.splitlines():
        print("The probe did not confirm that the test created all expected pages.")
        return 1

    # The test confirmed 50 pages existed. Check only metadata in its unique temp tree.
    pending = list(home.glob("paperbeaver-cz-*/home/users/timer-probe-*/paperwork/citizenship/evidence.html"))
    expired_late = 0
    while pending:
        for page in pending[:]:
            try:
                modified = page.stat().st_mtime
            except FileNotFoundError:
                pending.remove(page)
                continue
            if time.time() >= modified + PAGE_DEADLINE:
                expired_late += 1
                pending.remove(page)
        if pending:
            time.sleep(0.02)

    time.sleep(max(0, sample_at - time.monotonic()))
    rows = processes()
    groups |= timer_groups(rows, home)
    remaining = sum(group in groups for group, _ in rows)
    print(f"Pages removed by the TTL check: {PAGE_COUNT - expired_late}/{PAGE_COUNT}")
    print(f"Attributable cleanup subprocesses after 5 seconds: {remaining}")
    return int(remaining > 10 or expired_late > 0)


if __name__ == "__main__":
    with TemporaryDirectory(prefix="paperbeaver-timer-probe-", dir="/tmp") as directory:
        # Use the same spelling in ps that the test receives in TMPDIR.
        home = Path(directory)
        try:
            status = run(home)
        finally:
            for group in timer_groups(processes(), home):
                try:
                    os.killpg(int(group), signal.SIGTERM)
                except ProcessLookupError:
                    pass
    raise SystemExit(status)
