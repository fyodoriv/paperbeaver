#!/usr/bin/env bash
# US-02 (error): the page is not built and pnpm is missing: the command says what to install.
set -euo pipefail
source "$(dirname "$0")/lib.sh"
mkdir -p "$E2E_TMP/repo/web"
cp -R "$ROOT/bin" "$E2E_TMP/repo/"
cp -R "$ROOT/web/src" "$ROOT/web/index.html" "$ROOT/web/package.json" "$ROOT/web/vite.config.ts" "$E2E_TMP/repo/web/"
CODE=0
OUT="$(PATH=/usr/bin:/bin "$E2E_TMP/repo/bin/paperbeaver" web --print 2>&1)" || CODE=$?
[ "$CODE" -ne 0 ] || fail "it said it worked with no pnpm"
has "pnpm is missing. Install it:"
echo "ok US-02 no pnpm"
