# shellcheck shell=bash disable=SC2034  # OUT and CODE are read by the stories
# Shared by the story tests. Source it; do not run it.
# Every run gets a scratch data folder, a scratch settings file and a fake key,
# so no test can reach real data, the real Keychain or a Touch ID prompt.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
E2E_TMP="$(cd "$(mktemp -d "${TMPDIR:-/tmp}/paperbeaver-e2e.XXXXXX")" && pwd -P)"
trap 'rm -rf "$E2E_TMP"' EXIT
unset PAPERBEAVER_ROOT PAPERBEAVER_USER
# CI names a base and, on a push, a proven commit for the real checks. The stories make their own
# repositories.
unset CHECK_BASE CHECK_PROVEN
export PAPERBEAVER_PRIVATE="$E2E_TMP/private" PAPERBEAVER_SETTINGS="$E2E_TMP/settings.toml"
export PAPERBEAVER_TEST_VAULT_KEY=0101010101010101010101010101010101010101010101010101010101010101
mkdir -p "$PAPERBEAVER_PRIVATE"

# The day that the guide check stories read the rows on, with tests/e2e/pin.mjs. Their results must
# not move with the calendar: the check doubts a term that ends this year, and refuses an office row
# that was read more than 90 days ago.
export PIN_DAY=2026-12-31
# pin_rows COPY: each row of the copy was checked on that day.
pin_rows() {
  local f
  for f in "$1"/web/src/exam/questions/*.json; do
    jq --arg day "$PIN_DAY" 'map((if .checked then .checked = $day else . end)
      | (if .now then .now.checked = $day else . end))' "$f" > "$E2E_TMP/pinned.json"
    cp "$E2E_TMP/pinned.json" "$f"
  done
}

fail() { echo "FAIL: $*" >&2; [ -n "${OUT:-}" ] && printf -- '--- last output ---\n%s\n' "$OUT" >&2; exit 1; }
# try ARGS: runs bin/paperbeaver with no terminal, like an agent. Sets OUT and CODE.
try() { CODE=0; OUT="$("$ROOT/bin/paperbeaver" "$@" </dev/null 2>&1)" || CODE=$?; }
ok() { try "$@"; [ "$CODE" -eq 0 ] || fail "exit $CODE from: $*"; }
has() { local n; for n in "$@"; do [[ "$OUT" == *"$n"* ]] || fail "missing: $n"; done; }
lacks() { local n; for n in "$@"; do [[ "$OUT" != *"$n"* ]] || fail "unexpected: $n"; done; }
