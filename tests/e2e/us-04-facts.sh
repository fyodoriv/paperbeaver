#!/usr/bin/env bash
# US-04 (happy): guide quotes, process facts, the web copy and the action list all agree.
set -euo pipefail
source "$(dirname "$0")/lib.sh"
cd "$ROOT"
node scripts/check-processes.mjs
code=0; node scripts/check-guide.mjs || code=$?
# 3 = canada.ca is unreachable and nothing is cached: not a wrong fact.
case "$code" in
  0) ;;
  3) echo "SKIP: guide quotes not checked (offline)" ;;
  *) fail "guide quotes" ;;
esac
scripts/export-guides.sh --check
bash tests/action-parity.sh
echo "ok US-04 facts"
