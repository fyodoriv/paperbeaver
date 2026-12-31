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

# The address can also be plain text in the title, in the path, or in an error.
cat > "$E2E_TMP/fake.mjs" <<'JS'
globalThis.fetch = async () => ({
  ok: true,
  status: 200,
  url: "https://blocked.example.com/why/203.0.113.7/2001%3Adb8%3A%3A7/end",
  text: async () => `<title>Blocked 203.0.113.7 and 2001:db8:0:0:0:0:0:7 or 2001:db8::7 at 10:30:45</title><main>other words</main>`,
});
JS
run check-guide.mjs
[ "$CODE" -eq 1 ] || fail "guide check: exit $CODE, not 1"
has 'title "Blocked (IP address) and (IP address) or (IP address) at 10:30:45"' \
  "from https://blocked.example.com/why/(IP address)/(IP address)/end"
lacks "203.0.113.7" "db8"
run check-processes.mjs --live
lacks "203.0.113.7" "db8"
echo 'globalThis.fetch = async () => { throw new Error("connect ECONNREFUSED 203.0.113.7:443"); };' > "$E2E_TMP/fake.mjs"
run check-guide.mjs
has "connect ECONNREFUSED (IP address):443"
lacks "203.0.113.7"
run check-processes.mjs --live
has "(connect ECONNREFUSED (IP address):443)"
lacks "203.0.113.7"

cat > "$E2E_TMP/fake.mjs" <<'JS'
const sent = "https://blocked.example.com/why?ip=203.0.113.7#from=203.0.113.7";
globalThis.fetch = async () => ({ ok: true, status: 200, url: sent, text: async () => "<main>other words</main>" });
JS
run check-processes.mjs --live
[ "$CODE" -eq 1 ] || fail "process check: exit $CODE, not 1"
has "(redirects to https://blocked.example.com/why)"
lacks "203.0.113.7" "?ip=" "#from="
echo "ok US-04 redirect address"
