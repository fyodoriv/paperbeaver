#!/usr/bin/env bash
# US-04 (happy): guide quotes, process facts, the web copy and the action list all agree.
set -euo pipefail
source "$(dirname "$0")/lib.sh"
cd "$ROOT"
node scripts/check-processes.mjs
node scripts/check-guide.mjs || fail "guide quotes: a problem, or not checked"
scripts/export-guides.sh --check
bash tests/action-parity.sh
echo "ok US-04 facts"
