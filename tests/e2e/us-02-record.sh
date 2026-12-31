#!/usr/bin/env bash
# US-02 (failed checks): a failed browser check saves what a person needs to see the cause
# (web/e2e/record.proof.mjs makes one failure of each kind and reads the record back).
set -euo pipefail
source "$(dirname "$0")/lib.sh"
[ -d "$ROOT/web/node_modules" ] || (cd "$ROOT/web" && pnpm install --frozen-lockfile --silent)
# The proof runs the code it tests, so a broken crash handler there could end a failed proof with
# exit 0. Only its last line says that every assertion passed.
OUT="$(node "$ROOT/web/e2e/record.proof.mjs")" || fail "the proof failed"
[ "$(tail -n 1 <<<"$OUT")" = "record proof: passed" ] || fail "the proof did not reach its end"
echo "ok US-02 record of a failed check"
