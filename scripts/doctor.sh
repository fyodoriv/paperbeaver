#!/usr/bin/env bash
# Health check. One line per check: "ok", or "FAIL" plus the exact fix.
# Exit 0 only when every check passes. Content-free: it never reads user data
# (the sealed folder has its own check: bin/paperbeaver doctor).
set -uo pipefail
cd "$(dirname "$0")/.."
source scripts/node-version.sh

fails=0
ok() { echo "ok    $1"; }
fail() { echo "FAIL  $1 -> fix: $2"; fails=$((fails + 1)); }
need() { if command -v "$1" >/dev/null 2>&1; then ok "$1 installed"; else fail "$1 missing" "$2"; fi; }

need git "install git"
need cargo "curl https://sh.rustup.rs -sSf | sh"
need node "mise use node@lts"
# A note, not a FAIL: the tracker needs no Node, and the page is also a website.
if command -v node >/dev/null 2>&1; then
  if ! node_builds_page; then old_node_message | sed 's/^/note  /'
  elif ! node_runs_tests; then
    echo "note  Node $(node --version) builds the page. Its unit tests need 22.22.2 or newer 22, 24.15 or newer 24, or 26."
  fi
fi
need pnpm "npm i -g pnpm"
need jq "brew install jq"
need curl "brew install curl"
if [ "$(uname)" = Darwin ]; then
  # Touch ID goes through swift, the key through security.
  [ -x /usr/bin/swift ] && ok "swift installed" || fail "swift missing" "xcode-select --install"
  [ -x /usr/bin/security ] && ok "security installed" || fail "security missing" "it ships with macOS"
else
  echo "note  not macOS: the trainer works, the sealed tracker does not"
fi

if [ -f .env.example ]; then
  for key in $(grep -E '^[A-Z][A-Z0-9_]*=.*# required' .env.example | cut -d= -f1); do
    if grep -qE "^$key=.+" .env 2>/dev/null || [ -n "${!key:-}" ]; then ok "env $key set"
    else fail "env $key empty" "set it in .env (see .env.example)"; fi
  done
fi
[ -d .metrics ] && ok ".metrics/ exists" || fail ".metrics/ missing" "scripts/setup.sh"
[ -d private ] && ok "private/ exists (ignored by git)" || fail "private/ missing" "scripts/setup.sh"

[ "$fails" -eq 0 ] && echo "doctor: all checks passed" || echo "doctor: $fails check(s) failed"
[ "$fails" -eq 0 ]
