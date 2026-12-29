#!/usr/bin/env bash
# US-02 (happy): the trainer builds into one file, and every view works on phone and
# desktop, light and dark (web/e2e/comfort.mjs drives it in a real browser).
set -euo pipefail
source "$(dirname "$0")/lib.sh"
[ -d "$ROOT/web/node_modules" ] || (cd "$ROOT/web" && pnpm install --frozen-lockfile --silent)
ok web --print
page="$ROOT/web/dist/index.html"
[ -s "$page" ] || fail "no built page"
# One self-contained file: nothing to load beside it.
! grep -qE '<script[^>]+src=|<link[^>]+rel="stylesheet"' "$page" || fail "the page loads another file"
node "$ROOT/web/e2e/comfort.mjs"
echo "ok US-02 study"
