#!/usr/bin/env bash
# US-03 (happy): track paperwork privately: public steps, progress marks, sealed state,
# and application answers whose ID numbers never come back out.
set -euo pipefail
source "$(dirname "$0")/lib.sh"

ok list
has "Canadian citizenship (adult)" "passport" "permanent resident card"
ok steps citizenship
has "presence:" "[only you]"
# The very first command that saves may be `put` (#68): every folder it makes is private.
for who in "" sam; do
  printf 'pr_date = "2022-01-01"\n' >"$E2E_TMP/first.toml"
  ok ${who:+--user "$who"} citizenship put "$E2E_TMP/first.toml"
  ok ${who:+--user "$who"} doctor
  lacks FAIL
  rm -rf "$PAPERBEAVER_PRIVATE" && mkdir -p "$PAPERBEAVER_PRIVATE"
done

ok mark citizenship pr-status done
ok show citizenship
has "✓ pr-status" "private: dates, notes and files show with --reveal"
try presence citizenship
has "enter the day you became a PR first"
ok doctor
has "test key (PAPERBEAVER_TEST_VAULT_KEY)" "1 encrypted file"

# Synthetic answers: the scratch file goes, the draft is sealed, ID numbers stay hidden.
scratch="$E2E_TMP/answers.toml"
(umask 077; printf 'uci = "CANARY0001"\n[taxes]\nsin = "CANARY0002"\n' >"$scratch")
ok citizenship put "$scratch"
lacks CANARY
[ ! -e "$scratch" ] || fail "put left the scratch file"
ok citizenship show
has "hidden: an ID number"
lacks CANARY
ok citizenship status
has "uci"
lacks CANARY
! grep -rq CANARY "$PAPERBEAVER_PRIVATE" || fail "a plain value is on disk"
echo "ok US-03 paperwork"
