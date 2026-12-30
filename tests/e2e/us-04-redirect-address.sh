#!/usr/bin/env bash
# US-04 (error): a bot check can send a script to an address whose query holds the IP address of
# this computer. The checks print such an address as host and path only. The real scripts run on a
# copy, with a made-up website and a made-up IP address.
set -euo pipefail
source "$(dirname "$0")/lib.sh"
COPY="$E2E_TMP/copy"
mkdir -p "$COPY/web/src/exam" "$COPY/engine"
cp -R "$ROOT/scripts" "$COPY/"
cp -R "$ROOT/web/src/exam/questions" "$COPY/web/src/exam/"
cp -R "$ROOT/engine/processes" "$COPY/engine/"

# 203.0.113.7 is an address kept for examples (RFC 5737).
cat > "$E2E_TMP/fake.mjs" <<'JS'
const sent = "https://blocked.example.com/why?ip=203.0.113.7#from=203.0.113.7";
globalThis.fetch = async () => ({
  ok: true,
  status: 200,
  url: sent,
  text: async () => `<title>Check ${sent}</title><main>other words</main>`,
});
JS
run() {
  CODE=0
  OUT="$(CHECK_GUIDE_WAIT_MS=0 GITHUB_EVENT_NAME=pull_request GITHUB_EVENT_PATH="" GITHUB_ACTIONS=true \
    node --import="file://$E2E_TMP/fake.mjs" "$COPY/scripts/$1" ${2:-} 2>&1)" || CODE=$?
}

run check-guide.mjs
[ "$CODE" -eq 1 ] || fail "guide check: exit $CODE, not 1"
has "from https://blocked.example.com/why" 'title "Check https://blocked.example.com/why"'
lacks "203.0.113.7" "?ip=" "#from="

run check-processes.mjs --live
[ "$CODE" -eq 1 ] || fail "process check: exit $CODE, not 1"
has "(redirects to https://blocked.example.com/why)"
lacks "203.0.113.7" "?ip=" "#from="
echo "ok US-04 redirect address"
