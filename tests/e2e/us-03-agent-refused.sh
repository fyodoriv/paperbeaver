#!/usr/bin/env bash
# US-03 (error): an agent (no terminal) cannot read or type private values.
set -euo pipefail
source "$(dirname "$0")/lib.sh"

# refused WANT ARGS: exit 2 and the reason, with no private value echoed.
refused() {
  local want="$1"; shift
  try "$@"
  [ "$CODE" -eq 2 ] || fail "exit $CODE, want 2: $*"
  has "$want"
  lacks CANARY
}

for verb in set trip untrip temp untemp; do
  refused "only you" "$verb" citizenship pr_date CANARY-VALUE
done
refused "only you" attach citizenship passport-pages "$E2E_TMP/CANARY-scan.pdf"
refused "only you" export-file citizenship x --out "$E2E_TMP/out"
refused "only you" mark citizenship taxes done --add-note
refused "only you" presence citizenship --sign
refused "only you" adopt
for verb in show files presence; do
  refused "works only in a terminal" "$verb" citizenship --reveal
done
refused "only in your own terminal" citizenship show --reveal
[ ! -e "$PAPERBEAVER_PRIVATE/paperwork/state.sqv" ] || fail "a value was saved without the owner"
echo "ok US-03 agent refused"
