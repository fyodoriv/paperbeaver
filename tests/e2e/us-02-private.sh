#!/usr/bin/env bash
# US-02 (private): progress is only in the browser's localStorage, the page never sends it, and
# Delete removes all of it (web/e2e/privacy.mjs). The anonymous counts hold nothing else, and
# "no" stops them (web/e2e/count.mjs). Both run in a real browser.
# Two broken copies of the page then show that the count check can fail.
set -euo pipefail
source "$(dirname "$0")/lib.sh"
[ -d "$ROOT/web/node_modules" ] || (cd "$ROOT/web" && pnpm install --frozen-lockfile --silent)
ok web --print
node "$ROOT/web/e2e/privacy.mjs"
node "$ROOT/web/e2e/count.mjs"

# Mutation testing: the count check must fail on each named broken copy of the page.
for broken in two-practice-counts no-keepalive; do
  copy="$E2E_TMP/$broken"
  mkdir -p "$copy/web"
  (cd "$ROOT/web" && cp -R src e2e public index.html package.json tsconfig.json vite.config.ts "$copy/web/")
  ln -s "$ROOT/web/node_modules" "$copy/web/node_modules"
  node "$ROOT/tests/e2e/broken-copies.mjs" "$broken" "$copy" || fail "cannot make the broken copy $broken"
  (cd "$copy/web" && ./node_modules/.bin/vite build >/dev/null) || fail "the broken copy $broken does not build"
  if OUT="$(node "$copy/web/e2e/count.mjs" 2>&1)"; then fail "the broken copy '$broken' was not caught"; fi
  [[ "$OUT" == *"keepalive"* ]] || fail "the broken copy '$broken' failed for another reason"
  OUT=
done
echo "ok US-02 broken copies: 2 of 2 counts caught"
echo "ok US-02 private"
