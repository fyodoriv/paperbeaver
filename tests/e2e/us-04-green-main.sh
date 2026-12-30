#!/usr/bin/env bash
# US-04 (error): only a push run of this repository's own main may be the "last green main".
# A fork can have a green pull request run from a branch that it calls main.
# The filter that CI uses runs on saved answers of the GitHub API.
set -euo pipefail
source "$(dirname "$0")/lib.sh"
FILTER="$ROOT/scripts/last-green-main.jq"
CI="$ROOT/.github/workflows/ci.yml"

run_of() { printf '{"head_sha":"%s","head_branch":"%s","event":"%s","head_repository":{"full_name":"%s"}}' "$@"; }
pick() { OUT="$(printf '{"workflow_runs":[%s]}' "$(IFS=,; echo "$*")" | jq -r --arg repo owner/app -f "$FILTER")"; }
FORK="$(run_of fork111 main pull_request stranger/app)"
FORK_PUSH="$(run_of fork222 main push stranger/app)"
OWN_PR="$(run_of pr333 main pull_request owner/app)"
OTHER="$(run_of other444 feature push owner/app)"
GOOD="$(run_of good555 main push owner/app)"
GONE='{"head_sha":"gone666","head_branch":"main","event":"push","head_repository":null}'

pick "$FORK" "$FORK_PUSH" "$OWN_PR" "$OTHER" "$GONE" "$GOOD"
[ "$OUT" = good555 ] || fail "not the push run of our own main: $OUT"
pick "$FORK"; [ -z "$OUT" ] || fail "a fork's run is taken: $OUT"
# An error answer of the API names no commit.
OUT="$(echo '{"message":"Not Found"}' | jq -r --arg repo owner/app -f "$FILTER")"
[ -z "$OUT" ] || fail "an error answer is taken: $OUT"

# CI asks for push runs of main only, and reads the answer with this filter.
OUT="$(cat "$CI")"
has 'runs?branch=main&event=push&status=success&per_page=20' 'scripts/last-green-main.jq'
echo "ok US-04 green main"
