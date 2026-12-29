#!/usr/bin/env bash
# US-01 (happy): a new user runs the one-line setup and gets a healthy machine.
# Works on a scratch copy, so the real checkout and its private/ are never touched.
set -euo pipefail
source "$(dirname "$0")/lib.sh"
scratch="$E2E_TMP/repo"
mkdir "$scratch"
# `cat` drains the stream: macOS tar stops early and the writer would fail under pipefail.
tar -C "$ROOT" --exclude=.git --exclude=node_modules --exclude=target --exclude=private \
  --exclude=.env --exclude=.metrics --exclude=.cache -cf - . | { tar -C "$scratch" -xf -; cat >/dev/null; }
skip=1; [ "${E2E_COLD:-0}" = 1 ] && skip=0
OUT="$(cd "$scratch" && SETUP_SKIP_DEPS=$skip scripts/setup.sh 2>&1)" || fail "setup failed"
has "doctor: all checks passed"
[ -d "$scratch/private" ] || fail "setup did not create private/"
echo "ok US-01 setup"
