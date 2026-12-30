#!/usr/bin/env bash
# US-01 (error): Node is too old to build the page. Doctor and setup say so; nobody is stopped.
set -euo pipefail
source "$(dirname "$0")/lib.sh"
unset BASH_ENV # a shell startup file may put the real Node back in front of the fake one
mkdir -p "$E2E_TMP/fake" "$E2E_TMP/repo/web"
node_says() { printf '#!/bin/sh\necho %s\n' "$1" >"$E2E_TMP/fake/node" && chmod +x "$E2E_TMP/fake/node"; }
doctor() { OUT="$(PATH="$E2E_TMP/fake:$PATH" "$ROOT/scripts/doctor.sh" 2>&1)" || true; }

for old in v18.20.8 v20.18.3 v21.7.3 v22.11.0; do
  node_says "$old"
  doctor
  has "note  Node $old is too old to build the web page" "The tracker needs no Node."
done
for builds in v20.19.0 v22.12.0 v22.22.1 v24.10.0 v25.9.0; do
  node_says "$builds"
  doctor
  lacks "too old"
  has "note  Node $builds builds the page. Its unit tests need"
done
for tests in v22.22.2 v24.15.0 v26.0.0; do
  node_says "$tests"
  doctor
  lacks "too old" "unit tests need"
done

# Setup on a scratch copy with an old Node: it finishes, and offers the website.
cp -R "$ROOT/bin" "$ROOT/scripts" "$E2E_TMP/repo/"
node_says v18.20.8
OUT="$(cd "$E2E_TMP/repo" && PATH="$E2E_TMP/fake:$PATH" SETUP_SKIP_DEPS=1 SETUP_SKIP_LINK=1 HOME="$E2E_TMP/home" scripts/setup.sh 2>&1)" || fail "setup stopped on an old Node"
has "Node v18.20.8 is too old" "The tracker is ready" "https://fyodoriv.github.io/paperbeaver/"
lacks "opens the app in your browser"
# The command itself says it too, and does not try to build.
command -v pnpm >/dev/null || { echo "ok US-01 old Node (no pnpm: command check skipped)"; exit 0; }
cp -R "$ROOT/web/src" "$ROOT/web/index.html" "$ROOT/web/package.json" "$ROOT/web/vite.config.ts" "$E2E_TMP/repo/web/"
CODE=0
OUT="$(PATH="$E2E_TMP/fake:$PATH" "$E2E_TMP/repo/bin/paperbeaver" web --print 2>&1)" || CODE=$?
[ "$CODE" -ne 0 ] || fail "it built with an old Node"
has "is too old to build the web page"
lacks "Building the web app"
echo "ok US-01 old Node"
