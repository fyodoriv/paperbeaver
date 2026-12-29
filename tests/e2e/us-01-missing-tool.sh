#!/usr/bin/env bash
# US-01 (error): a tool is missing, and the doctor names it and says how to fix it.
set -euo pipefail
source "$(dirname "$0")/lib.sh"
CODE=0
OUT="$(PATH=/usr/bin:/bin "$ROOT/scripts/doctor.sh" 2>&1)" || CODE=$?
[ "$CODE" -ne 0 ] || fail "doctor passed with no cargo on PATH"
has "FAIL  cargo missing -> fix:" "FAIL  pnpm missing -> fix:"
echo "ok US-01 missing tool"
