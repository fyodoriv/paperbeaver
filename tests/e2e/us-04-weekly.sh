#!/usr/bin/env bash
# US-04 (error): in the weekly run one refused page does not hide the other steps: the gate runs
# every step and then fails. A pull request gate stops at the first failed step.
# The real gate runs on a copy. Its tools are stand-ins that only say that they ran.
set -euo pipefail
source "$(dirname "$0")/lib.sh"
COPY="$E2E_TMP/copy"
mkdir -p "$COPY/scripts" "$COPY/bin" "$COPY/engine" "$COPY/evals" "$COPY/web/node_modules" "$E2E_TMP/tools"
cp "$ROOT/scripts/check.sh" "$COPY/scripts/"
stub() { printf '#!/bin/sh\necho "RAN %s $*"\n%s\n' "$(basename "$1")" "${2:-}" > "$1"; chmod +x "$1"; }
for f in check-docs.sh export-guides.sh e2e.sh; do stub "$COPY/scripts/$f"; done
stub "$COPY/bin/paperbeaver"
stub "$COPY/evals/run.sh"
for f in pnpm cargo gitleaks; do stub "$E2E_TMP/tools/$f"; done
# The guide step fails. A personal BASH_ENV can put other tools first on PATH: drop it.
unset BASH_ENV
stub "$E2E_TMP/tools/node" 'case "$*" in *check-guide*) exit 3 ;; esac'

run() {
  CODE=0
  OUT="$(cd "$COPY" && PATH="$E2E_TMP/tools:$PATH" GITHUB_EVENT_NAME="$1" NO_CACHE=1 bash scripts/check.sh 2>&1)" || CODE=$?
  [ "$CODE" -eq 1 ] || fail "exit $CODE, not 1"
}

run schedule
has "RAN node scripts/check-guide.mjs" "RAN node scripts/make-feed.mjs" "RAN pnpm -s typecheck" \
  "RAN paperbeaver build" "RAN e2e.sh" "failed: guide"
lacks "gate passed"
run pull_request
has "step 'guide' failed"
lacks "make-feed" "RAN e2e.sh" "gate passed"

# The story files too: a failed one does not stop the later ones in the weekly run.
STORIES="$E2E_TMP/stories"
mkdir -p "$STORIES/scripts" "$STORIES/tests/e2e"
cp "$ROOT/scripts/e2e.sh" "$STORIES/scripts/"
stub "$STORIES/tests/e2e/us-1.sh" 'exit 1'
stub "$STORIES/tests/e2e/us-2.sh"
stories() {
  CODE=0
  OUT="$(GITHUB_EVENT_NAME="$1" bash "$STORIES/scripts/e2e.sh" 2>&1)" || CODE=$?
  [ "$CODE" -eq 1 ] || fail "story files: exit $CODE, not 1"
}
stories schedule
has "RAN us-2.sh" "e2e: failed: tests/e2e/us-1.sh"
lacks "passed"
stories pull_request
lacks "RAN us-2.sh" "passed"
echo "ok US-04 weekly run"
