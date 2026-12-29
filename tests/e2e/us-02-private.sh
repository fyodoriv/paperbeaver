#!/usr/bin/env bash
# US-02 (private): progress is only in the browser's localStorage, the page cannot send it
# anywhere, and Delete removes all of it (web/e2e/privacy.mjs drives it in a real browser).
set -euo pipefail
source "$(dirname "$0")/lib.sh"
[ -d "$ROOT/web/node_modules" ] || (cd "$ROOT/web" && pnpm install --frozen-lockfile --silent)
ok web --print
node "$ROOT/web/e2e/privacy.mjs"
echo "ok US-02 private"
