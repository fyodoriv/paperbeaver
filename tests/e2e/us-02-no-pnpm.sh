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
# An update that changes only a lockfile or an icon must build again, not keep the old page.
mkdir -p "$E2E_TMP/repo/web/dist" "$E2E_TMP/repo/web/public"
for changed in pnpm-lock.yaml public/icon.svg; do
  touch "$E2E_TMP"/repo/web/{pnpm-lock.yaml,public/icon.svg}
  find "$E2E_TMP/repo/web" -type f -exec touch -t 202001010000 {} +
  touch -t 202101010000 "$E2E_TMP/repo/web/dist/index.html"
  touch "$E2E_TMP/repo/web/$changed"
  OUT="$(PATH=/usr/bin:/bin "$E2E_TMP/repo/bin/paperbeaver" web --print 2>&1)" && fail "kept the old page after $changed changed"
  has "pnpm is missing. Install it:"
done
echo "ok US-02 no pnpm"
