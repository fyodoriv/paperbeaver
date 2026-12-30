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
command -v pnpm >/dev/null || { echo "ok US-01 old Node (no pnpm: command check skipped)"; exit 0; }
# The command itself. A fake `open` records what it would open; a built engine stands in for cargo.
printf '#!/bin/sh\necho "$@" >>"%s/opened"\n' "$E2E_TMP" >"$E2E_TMP/fake/open" && chmod +x "$E2E_TMP/fake/open"
repo="$E2E_TMP/repo" page="$E2E_TMP/repo/web/dist/index.html"
cp -R "$ROOT/web/src" "$ROOT/web/index.html" "$ROOT/web/package.json" "$ROOT/web/vite.config.ts" "$repo/web/"
mkdir -p "$repo/engine/src" "$repo/engine/processes" "$repo/engine/assets" "$repo/engine/target/release"
touch "$repo"/engine/{Cargo.toml,Cargo.lock}
find "$repo/engine" -exec touch -t 202001010000 {} +
touch "$repo/engine/target/release/paperbeaver" && chmod +x "$repo/engine/target/release/paperbeaver"
# run ARGS: stdout in OUT, stderr in ERR, exit code in CODE.
run() {
  CODE=0
  OUT="$(PATH="$E2E_TMP/fake:$PATH" "$repo/bin/paperbeaver" "$@" 2>"$E2E_TMP/err")" || CODE=$?
  ERR="$(cat "$E2E_TMP/err")"
}
says_old() { [[ "$ERR" == *"is too old to build the web page"*"https://fyodoriv.github.io/paperbeaver/"* ]] || fail "no message on stderr for: $*; got: $ERR"; }

# No page: a plain start ends well, so the documented install line does not end in an error.
run
[ "$CODE" -eq 0 ] || fail "plain start with no page: exit $CODE"
says_old plain
[ ! -e "$E2E_TMP/opened" ] || fail "it opened something with no page"
# No page: a script asking for the path, or for a build, must not read success.
for args in "web --print" build; do
  read -ra words <<<"$args"
  run "${words[@]}"
  [ "$CODE" -eq 1 ] || fail "$args with no page: exit $CODE"
  says_old "$args"
  lacks "index.html"
done

# A page built before, older than the code (as after git pull): it still opens.
mkdir -p "$repo/web/dist" && echo "old page" >"$page" && touch -t 202001010000 "$page"
run web --print
[ "$CODE" -eq 0 ] || fail "--print with an old page: exit $CODE"
[ "$OUT" = "$page" ] || fail "--print did not print only the page path"
says_old "--print"
run
[ "$CODE" -eq 0 ] || fail "plain start with an old page: exit $CODE"
says_old plain
if [ "$(uname)" = Darwin ]; then grep -qF "$page" "$E2E_TMP/opened" || fail "it did not open the old page"; else has "$page"; fi
run build
[ "$CODE" -eq 1 ] || fail "build with an old page: exit $CODE"
[ "$(cat "$page")" = "old page" ] || fail "the old page changed"

# A node that prints no version, as a version manager with no version set: not called "too old".
printf '#!/bin/sh\nexit 126\n' >"$E2E_TMP/fake/node"
doctor
has "note  Node did not report a version"
lacks "too old"
OUT="$(cd "$repo" && PATH="$E2E_TMP/fake:$PATH" SETUP_SKIP_DEPS=1 SETUP_SKIP_LINK=1 HOME="$E2E_TMP/home" scripts/setup.sh 2>&1)" || fail "setup stopped on a node with no version"
has "Node did not report a version" "The tracker is ready"
echo "ok US-01 old Node"
