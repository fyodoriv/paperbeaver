#!/usr/bin/env bash
# US-02 (navigation): every view opens by tap, Back, Forward, reload, direct link, wrong link, new
# tab and keyboard, on a phone and a desktop (web/e2e/navigation.mjs drives it in a real browser).
set -euo pipefail
source "$(dirname "$0")/lib.sh"
[ -d "$ROOT/web/node_modules" ] || (cd "$ROOT/web" && pnpm install --frozen-lockfile --silent)
ok web --print
node "$ROOT/web/e2e/navigation.mjs"
echo "ok US-02 navigation"
