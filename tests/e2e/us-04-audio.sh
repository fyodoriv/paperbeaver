#!/usr/bin/env bash
# US-04 (error): the audio check waits and tries again like the guide check. A website that refuses
# does not stop a pull request that changes no audio chapter. A missing file or page always fails.
# The real script runs on a copy, against a local fake server.
set -euo pipefail
source "$(dirname "$0")/lib.sh"
COPY="$E2E_TMP/copy"
mkdir -p "$COPY/web/src/exam" "$COPY/web/public"
cp -R "$ROOT/scripts" "$COPY/"
cp "$ROOT/web/src/exam/audio.json" "$COPY/web/src/exam/"
cp "$ROOT/web/public/listen.xml" "$COPY/web/public/"

# FAULT="<words in an address> <answer> [tries]", as in us-04-unreachable.sh.
cat > "$E2E_TMP/fake.mjs" <<'JS'
import fs from "node:fs";
import http from "node:http";
const { chapters } = JSON.parse(fs.readFileSync(`${process.env.COPY}/web/src/exam/audio.json`, "utf8"));
const [part, answer, tries] = (process.env.FAULT ?? "").split(" ");
// Wrong answers with HTTP 200: BIGGER=1 another size, UNLINKED=<file> no link, NO_RANGES=1.
const { BIGGER, UNLINKED, NO_RANGES } = process.env;
let left = Number(tries ?? Infinity);
const server = http.createServer((req, res) => {
  const url = new URL(req.url, "http://fake").searchParams.get("u");
  if (part && url.includes(part) && left-- > 0) {
    if (answer === "silent") return req.socket.destroy();
    return res.writeHead(Number(answer)).end();
  }
  const file = chapters.find((c) => url.endsWith(c.file));
  if (file) {
    const headers = { "content-length": file.bytes + (BIGGER ? 1 : 0) };
    return res.writeHead(200, NO_RANGES ? headers : { ...headers, "accept-ranges": "bytes" }).end();
  }
  res.end(chapters.map((c) => c.file).filter((f) => f !== UNLINKED).join(" "));
});
await new Promise((r) => server.listen(0, "127.0.0.1", r));
server.unref();
const real = fetch;
globalThis.fetch = (url, o) => {
  console.log(`ASKED ${url}`);
  return real(`http://127.0.0.1:${server.address().port}/?u=${encodeURIComponent(url)}`, o);
};
JS
echo 'globalThis.fetch = async (url) => { console.log(`ASKED ${url}`); throw new Error("offline"); };' \
  > "$E2E_TMP/offline.mjs"

# The copy is its own git repository: its first commit is the base that changes are compared to.
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE
g() { git -C "$COPY" -c user.name=t -c user.email=t@example.com -c commit.gpgsign=false -c core.hooksPath=/dev/null "$@"; }
g init -q
g add web scripts
g commit -qm base
g update-ref refs/remotes/origin/main HEAD

run() {
  CODE=0
  OUT="$(COPY="$COPY" FAULT="${2:-}" GITHUB_EVENT_NAME="$1" GITHUB_EVENT_PATH="${EVENT_PATH:-}" GITHUB_ACTIONS="${ACTIONS:-}" \
    CHECK_GUIDE_WAIT_MS=0 node --import="file://$E2E_TMP/${FAKE:-fake}.mjs" "$COPY/scripts/make-feed.mjs" --check --live 2>&1)" || CODE=$?
}
exits() { [ "$CODE" -eq "$1" ] || fail "exit $CODE, not $1"; }

AUDIO="$COPY/web/src/exam/audio.json"
run pull_request; exits 0; lacks "NOT CHECKED" "✗"; has " 0 problem(s), 0 check(s) not done"

# Every website that the audio check asks, one at a time: a 503 is not a failure for old chapters.
HOSTS="$(jq -r '[.read, .files, (.chapters[].now.source // empty)] | map(split("/")[2]) | unique[]' "$AUDIO")"
[ -n "$HOSTS" ] || fail "no hosts"
for host in $HOSTS; do
  for event in pull_request push ""; do
    run "$event" "$host 503"; exits 0; has "NOT CHECKED: https://$host" " 0 problem(s)"
    has " 0 problem(s), $(grep -c '^NOT CHECKED' <<<"$OUT") check(s) not done"
  done
  run schedule "$host 503"; exits 3; has "the weekly run needs every page"
done
ACTIONS=true run pull_request "ourcommons.ca 503"; exits 0; has "::warning title=check-audio::NOT CHECKED:"

# 3 tries: 2 refusals are enough to pass.
run pull_request "ourcommons.ca 503 2"; exits 0; lacks "NOT CHECKED"
run pull_request "ourcommons.ca silent"; exits 0; has "NOT CHECKED: https://www.ourcommons.ca"

# A missing file or page always fails.
FILE="$(jq -r '.chapters[0].file' "$AUDIO")"
for event in pull_request schedule; do
  run "$event" "$FILE 404"; exits 1; has "✗ $FILE: HTTP 404"
  run "$event" "ourcommons.ca 404"; exits 1; has "its source is not there"
done

# No network never passes.
for event in pull_request push ""; do FAKE=offline run "$event"; exits 3; has "no site answered"; done

# A new or changed chapter whose pages were not read must not pass.
cp "$AUDIO" "$E2E_TMP/same.json"
jq '.chapters[0].bytes += 1' "$E2E_TMP/same.json" > "$AUDIO"
(cd "$COPY" && node scripts/make-feed.mjs >/dev/null)
run pull_request "content/dam 503"; exits 3; has "new or changed" "$FILE"
run pull_request; exits 0
# Mutation testing. Each case passes on the real script; each named mistake in a copy of it
# (tests/e2e/broken-copies.mjs) must make its case fail.
cp -R "$COPY/scripts" "$E2E_TMP/good-scripts"
reset() {
  rm -rf "$COPY/scripts"
  cp -R "$E2E_TMP/good-scripts" "$COPY/scripts"
  cp "$E2E_TMP/same.json" "$AUDIO"
  (cd "$COPY" && node scripts/make-feed.mjs >/dev/null)
}
# stopped WORDS / failed WORDS: the run ends with 3 or 1 and says these words. No exit here.
stopped() { [ "$CODE" -eq 3 ] && [[ "$OUT" == *"$1"* ]]; }
failed() { [ "$CODE" -eq 1 ] && [[ "$OUT" == *"$1"* ]]; }
# moved JQ FAULT: audio.json changed, the feed made again, and the site down.
moved() {
  jq "$1" "$E2E_TMP/same.json" > "$AUDIO"
  (cd "$COPY" && node scripts/make-feed.mjs >/dev/null)
  run pull_request "$2"
  stopped "new or changed"
}
NOW_HOST="$(jq -r 'first(.chapters[] | .now.source // empty) | split("/")[2]' "$AUDIO")"
READ_HOST="$(jq -r '.read | split("/")[2]' "$AUDIO")"
CHAPTER="$(jq -r '.chapters[0].read' "$AUDIO")"
case_now() { moved '(first(.chapters[] | select(.now))).now.checked = "2026-01-01"' "$NOW_HOST 503"; }
case_read() { moved '.chapters[0].read = .chapters[1].read' "$READ_HOST 503"; }
case_addresses() { moved '.files += "./"' "$READ_HOST 503"; }
case_no_base() {
  printf '{"pull_request":{"base":{"sha":"%040d"}}}' 1 > "$E2E_TMP/event.json"
  EVENT_PATH="$E2E_TMP/event.json" run pull_request "ourcommons.ca 503"
  stopped "cannot read the base"
}
case_size() { BIGGER=1 run pull_request; failed "bytes, expected"; }
case_link() { UNLINKED="$FILE" run pull_request; failed "the page does not link $FILE"; }
case_dead_page() { run pull_request "$CHAPTER.html 404"; failed "$CHAPTER: the page is not there"; }
case_ranges() { NO_RANGES=1 run pull_request; failed "podcast apps cannot skip"; }
export BIGGER UNLINKED NO_RANGES
CAUGHT=0
for pair in now:claim-without-now read:claim-without-read addresses:claim-without-addresses \
  no_base:no-base-passes size:size-not-compared link:link-not-checked \
  dead_page:dead-page-passes ranges:ranges-not-checked; do
  case="${pair%%:*}" broken="audio-${pair#*:}"
  reset
  "case_$case" || fail "the good check fails the case $case"
  reset
  node "$ROOT/tests/e2e/broken-copies.mjs" "$broken" "$COPY" || fail "cannot make the broken copy $broken"
  if "case_$case"; then fail "the broken copy '$broken' was not caught"; fi
  CAUGHT=$((CAUGHT + 1))
done
echo "ok US-04 audio broken copies: $CAUGHT of 8 caught"
echo "ok US-04 audio"
