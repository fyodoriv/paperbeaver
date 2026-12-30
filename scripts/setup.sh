#!/usr/bin/env bash
# One-line setup: install everything, then prove the machine is ready.
# Safe to run again; each step skips work that is already done.
set -euo pipefail
cd "$(dirname "$0")/.."
source scripts/node-version.sh

step() { printf '\n==> %s\n' "$1"; }

step "Install missing tools"
# A new Homebrew is often not on PATH yet.
for b in /opt/homebrew/bin/brew /usr/local/bin/brew; do
  command -v brew >/dev/null 2>&1 || { [ -x "$b" ] && eval "$("$b" shellenv)"; } || true
done
missing=()
for tool in node pnpm jq cargo; do command -v "$tool" >/dev/null 2>&1 || missing+=("${tool/cargo/rust}"); done
if [ "${SETUP_SKIP_DEPS:-0}" = 1 ]; then
  echo "skipped (SETUP_SKIP_DEPS=1)"
elif [ "${#missing[@]}" -eq 0 ]; then
  echo "nothing is missing"
elif command -v brew >/dev/null 2>&1; then
  brew install "${missing[@]}"
else
  echo "Missing: ${missing[*]}. Install Homebrew (https://brew.sh), then run this again." >&2
  exit 1
fi

step "Install dependencies"
page=1
if command -v node >/dev/null 2>&1 && ! node_builds_page; then
  page=0
  old_node_message
fi
if [ "${SETUP_SKIP_DEPS:-0}" = 1 ]; then
  echo "skipped (SETUP_SKIP_DEPS=1)"
elif [ "$page" = 0 ]; then
  echo "Building the tracker only. The first build takes a minute or two."
  bin/paperbeaver help >/dev/null
else
  # From inside web/, pnpm and corepack both pick the version that package.json pins.
  (cd web && pnpm install --frozen-lockfile)
  echo "Building the app. The first build takes a minute or two."
  bin/paperbeaver build
fi

step "Create local folders (never committed)"
mkdir -p .metrics
mkdir -p private
[ -f .env ] || { [ -f .env.example ] && cp .env.example .env && echo "created .env from .env.example"; } || true

step "Install git hooks"
if [ -f lefthook.yml ] && command -v lefthook >/dev/null 2>&1; then
  lefthook install >/dev/null 2>&1 || echo "note: lefthook install skipped (a global core.hooksPath may own the hooks)"
fi

step "Put paperbeaver on your PATH"
link="$HOME/.local/bin/paperbeaver"
if [ "${SETUP_SKIP_LINK:-0}" = 1 ]; then
  echo "skipped (SETUP_SKIP_LINK=1)"
elif [ -e "$link" ] && ! [ "$link" -ef bin/paperbeaver ]; then
  echo "skipped: $link already belongs to another copy"
else
  mkdir -p "$HOME/.local/bin" && ln -sf "$PWD/bin/paperbeaver" "$link"
  echo "linked $link"
  case ":$PATH:" in *":$HOME/.local/bin:"*) ;; *) echo "note: add $HOME/.local/bin to your PATH, or run bin/paperbeaver" ;; esac
fi

step "Health check"
scripts/doctor.sh

if [ "$page" = 1 ]; then
  printf '\nReady. Next: run paperbeaver (or bin/paperbeaver). It opens the app in your browser.\n'
else
  printf '\nThe tracker is ready: run bin/paperbeaver list. For the practice test, open %s\n' "$SITE"
fi
