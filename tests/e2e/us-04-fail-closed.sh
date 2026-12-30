#!/usr/bin/env bash
# US-04 (error): with no network and no saved pages, nothing passes. A process with no source fails too.
set -euo pipefail
source "$(dirname "$0")/lib.sh"
COPY="$E2E_TMP/copy"
mkdir -p "$COPY/web/src/exam" "$COPY/engine"
cp -R "$ROOT/scripts" "$ROOT/tests" "$COPY/"
cp -R "$ROOT/web/src/exam/questions" "$COPY/web/src/exam/"
cp -R "$ROOT/engine/processes" "$COPY/engine/"
echo 'globalThis.fetch = async () => { throw new Error("offline"); };' > "$E2E_TMP/offline.mjs"

CODE=0
OUT="$(CHECK_GUIDE_WAIT_MS=0 NODE_OPTIONS="--import=file://$E2E_TMP/offline.mjs" bash "$COPY/tests/e2e/us-04-facts.sh" 2>&1)" || CODE=$?
[ "$CODE" -ne 0 ] || fail "the facts story passed with nothing checked"
has "Nothing was checked"
lacks "ok US-04 facts"

f="$COPY/engine/processes/$(ls "$COPY/engine/processes" | head -1)"
jq '.steps[0].items[0].sources = []' "$f" > "$E2E_TMP/p.json" && mv "$E2E_TMP/p.json" "$f"
CODE=0; OUT="$(node "$COPY/scripts/check-processes.mjs" 2>&1)" || CODE=$?
[ "$CODE" -eq 1 ] || fail "a process with no source passed (exit $CODE)"
has "needs a source"
echo "ok US-04 fail closed"
