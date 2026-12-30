#!/usr/bin/env bash
# US-02 (failed checks): a failed browser check saves what a person needs to see the cause
# (web/e2e/record.proof.mjs makes one failure of each kind and reads the record back).
set -euo pipefail
source "$(dirname "$0")/lib.sh"
[ -d "$ROOT/web/node_modules" ] || (cd "$ROOT/web" && pnpm install --frozen-lockfile --silent)
node "$ROOT/web/e2e/record.proof.mjs" >/dev/null
echo "ok US-02 record of a failed check"
