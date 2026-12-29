#!/usr/bin/env bash
# One-line setup: install everything, then prove the machine is ready.
# Safe to run again; each step skips work that is already done.
set -euo pipefail
cd "$(dirname "$0")/.."

step() { printf '\n==> %s\n' "$1"; }

step "Install dependencies"
if [ "${SETUP_SKIP_DEPS:-0}" = 1 ]; then
  echo "skipped (SETUP_SKIP_DEPS=1)"
else
  corepack enable >/dev/null 2>&1 || true
  pnpm -C web install --frozen-lockfile
  cargo fetch --manifest-path engine/Cargo.toml --locked
fi

step "Create local folders (never committed)"
mkdir -p .metrics
mkdir -p private
[ -f .env ] || { [ -f .env.example ] && cp .env.example .env && echo "created .env from .env.example"; } || true

step "Install git hooks"
if [ -f lefthook.yml ] && command -v lefthook >/dev/null 2>&1; then
  lefthook install >/dev/null 2>&1 || echo "note: lefthook install skipped (a global core.hooksPath may own the hooks)"
fi

step "Health check"
scripts/doctor.sh

printf '\nReady. Next: scripts/check.sh\n'
