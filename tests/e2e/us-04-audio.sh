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
let left = Number(tries ?? Infinity);
const server = http.createServer((req, res) => {
  const url = new URL(req.url, "http://fake").searchParams.get("u");
  if (part && url.includes(part) && left-- > 0) {
    if (answer === "silent") return req.socket.destroy();
    return res.writeHead(Number(answer)).end();
  }
  const file = chapters.find((c) => url.endsWith(c.file));
  if (file) return res.writeHead(200, { "content-length": file.bytes, "accept-ranges": "bytes" }).end();
  res.end(chapters.map((c) => c.file).join(" "));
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
  OUT="$(COPY="$COPY" FAULT="${2:-}" GITHUB_EVENT_NAME="$1" GITHUB_EVENT_PATH="" GITHUB_ACTIONS="${ACTIONS:-}" \
    CHECK_GUIDE_WAIT_MS=0 node --import="file://$E2E_TMP/${FAKE:-fake}.mjs" "$COPY/scripts/make-feed.mjs" --check --live 2>&1)" || CODE=$?
}
exits() { [ "$CODE" -eq "$1" ] || fail "exit $CODE, not $1"; }

AUDIO="$COPY/web/src/exam/audio.json"
run pull_request; exits 0; lacks "NOT CHECKED" "✗"

# Every website that the audio check asks, one at a time: a 503 is not a failure for old chapters.
HOSTS="$(jq -r '[.read, .files, (.chapters[].now.source // empty)] | map(split("/")[2]) | unique[]' "$AUDIO")"
[ -n "$HOSTS" ] || fail "no hosts"
for host in $HOSTS; do
  for event in pull_request push ""; do
    run "$event" "$host 503"; exits 0; has "NOT CHECKED: https://$host" " 0 problem(s)"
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
echo "ok US-04 audio"
