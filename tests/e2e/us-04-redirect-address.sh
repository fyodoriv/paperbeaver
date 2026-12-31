#!/usr/bin/env bash
# US-04 (error): a bot check can send a script to an address whose query holds the IP address of
# this computer, or name that address in any other words. The checks print an address as host and
# path only, and mask every digit of website and network text. The real scripts run on a copy, with a
# made-up website and a made-up IP address.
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
  rm -rf "$COPY/.cache" # No page of an earlier made-up site.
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
has 'title "Blocked ###.#.###.# and (cut) or (cut) at (cut)"' \
  "from https://blocked.example.com/why/###.#.###.#/(cut)/end"
lacks "203.0.113.7" "db8"
run check-processes.mjs --live
lacks "203.0.113.7" "db8"
echo 'globalThis.fetch = async () => { throw new Error("connect ECONNREFUSED 203.0.113.7:443"); };' > "$E2E_TMP/fake.mjs"
run check-guide.mjs
has "connect ECONNREFUSED ###.#.###.#:###"
lacks "203.0.113.7"
run check-processes.mjs --live
has "(connect ECONNREFUSED ###.#.###.#:###)"
lacks "203.0.113.7"
# An error code is our own word list: it prints as before.
echo 'globalThis.fetch = async () => { throw Object.assign(new Error("fetch failed"), { cause: { code: "ENOTFOUND" } }); };' \
  > "$E2E_TMP/fake.mjs"
run check-guide.mjs
has "(ENOTFOUND)"
run check-processes.mjs --live
has "(ENOTFOUND)"

# Every form that an address can take, one by one. None keeps a digit or a part of the IPv6 address.
# 3405803783 is 203.0.113.7 as one number.
MASKED="$(cd "$COPY" && node --input-type=module -e '
import { bare, mask } from "./scripts/download.mjs";
const forms = {
  dashed: "ip-203-0-113-7.example.com", encoded: "203%2E0%2E113%2E7", twice: "203%252E0%252E113%252E7",
  entity: "203&#46;0&#x2e;113&#46;7", colons: "2001%3Adb8%3A%3A7", glued: "rev2.203.0.113.7",
  port: "203.0.113.7:443", spaced: "203 . 0 . 113 . 7", number: "3405803783", wide: "２０３．０．１１３．７",
  label: "IPv6:2001:db8:0:0:0:0:0:7:443", full: "2001:0db8:0000:0000:0000:0000:0000:0007:443",
  brackets: "[2001:db8::7]:443", broken: "%ff 203.0.113.7",
  // Wide colons become plain ones before the cut.
  wideColons: "２００１：db8：：7",
};
const out = Object.entries(forms).map(([name, form]) => [name, mask(form)]);
out.push(["url", bare("https://ip-203-0-113-7.example.com/x/2001:db8::7?ip=203.0.113.7")]);
for (const [name, text] of out) console.log(`${name}=${text}`);
// Looked for here: grep reads a range of wide digits in one way on a Mac and refuses it on Linux.
const kept = out.filter(([, text]) => /\p{Nd}|db8/u.test(text)).map(([name]) => name);
console.log(`kept: ${kept.join(" ") || "none"}`);
')"
OUT="$MASKED"
has "kept: none" "dashed=ip-###-#-###-#.example.com" "broken=(text that cannot be decoded)" "number=##########" \
  "url=https://ip-###-#-###-#.example.com/x/(cut)" "wideColons=(cut)"

# A decoded line break or masked digits must not make a line that GitHub reads as a command.
PLANTED="$(cd "$COPY" && node --input-type=module -e '
import { mask } from "./scripts/download.mjs";
const forms = ["Blocked %0A##[error]planted", "Blocked &#10;##[error]planted", "%0D%0A12[error]planted",
  "%E2%80%A8##[error]planted", "%00%7F%C2%85%E2%80%A9##[error]planted", "Blocked %0A::error::planted", "a ＃＃［error］planted",
  "###[error]planted", "1234[error]planted"];
for (const form of forms) console.log(mask(form));
const bad = forms.map(mask).filter((t) => /[\p{Cc}\u2028\u2029]|##\[|::/u.test(t));
console.log(`unsafe: ${bad.length}`);
')"
OUT="$PLANTED"
has "unsafe: 0"

# The same through a whole run: no line starts with a command, and no line holds one.
cat > "$E2E_TMP/fake.mjs" <<'JS'
globalThis.fetch = async () => ({
  ok: true,
  status: 200,
  url: "https://blocked.example.com/why/%0A##[error]planted",
  text: async () => "<title>Blocked %0A##[error]planted %0A12[error]planted</title><main>other words</main>",
});
JS
run check-guide.mjs
[ "$CODE" -eq 1 ] || fail "guide check: exit $CODE, not 1"
has "planted"
N="$(grep -cE '^[[:space:]]*(##\[|::error)|##\[' <<<"$OUT" || true)"
[ "$N" -eq 0 ] || fail "$N lines hold a workflow command"

# An address from our own files is printed as we wrote it, also when a site adds a query to it.
cat > "$E2E_TMP/fake.mjs" <<'JS'
globalThis.fetch = async (asked) => ({
  ok: true,
  status: 200,
  url: `${asked.split("?")[0]}?ip=203.0.113.7`,
  text: async () => "<title>Hi</title><main>other words</main>",
});
JS
run check-guide.mjs
has "from https://www.canada.ca/en/immigration-refugees-citizenship/corporate/publications-manuals/discover-canada/read-online/canadas-history.html"
lacks "203.0.113.7" "?ip="

cat > "$E2E_TMP/fake.mjs" <<'JS'
const sent = "https://blocked.example.com/why?ip=203.0.113.7#from=203.0.113.7";
globalThis.fetch = async () => ({ ok: true, status: 200, url: sent, text: async () => "<main>other words</main>" });
JS
run check-processes.mjs --live
[ "$CODE" -eq 1 ] || fail "process check: exit $CODE, not 1"
has "(redirects to https://blocked.example.com/why)"
lacks "203.0.113.7" "?ip=" "#from="
echo "ok US-04 redirect address"
