#!/usr/bin/env bash
# US-04 (error): a website that refuses is "not checked" and does not stop a pull request; a dead page
# or a missing quote always does. The real script runs on a copy, against a local fake server.
set -euo pipefail
source "$(dirname "$0")/lib.sh"
COPY="$E2E_TMP/copy"
mkdir -p "$COPY/web/src/exam"
cp -R "$ROOT/scripts" "$COPY/"
cp -R "$ROOT/web/src/exam/questions" "$COPY/web/src/exam/"

# Every fetch goes to a server on this computer. A page holds all the words that the questions quote.
# FAULT="<words in an address> <answer> [tries]": that address answers so, for that many tries.
cat > "$E2E_TMP/fake.mjs" <<'JS'
import fs from "node:fs";
import http from "node:http";
const dir = `${process.env.COPY}/web/src/exam/questions`;
const all = fs.readdirSync(dir).flatMap((f) => JSON.parse(fs.readFileSync(`${dir}/${f}`, "utf8")));
const facts = [...all, ...all.map((q) => q.now).filter(Boolean)];
const [part, answer, tries] = (process.env.FAULT ?? "").split(" ");
let left = Number(tries ?? Infinity);
const server = http.createServer((req, res) => {
  const url = new URL(req.url, "http://fake").searchParams.get("u");
  if (part && url.includes(part) && left-- > 0) {
    if (answer !== "wrong-words") return res.writeHead(Number(answer)).end();
    return res.end("<main>other words</main>");
  }
  const words = facts.flatMap((q) =>
    q.source === url ? (q.proof ?? []) : q.chapter && url.endsWith(`/${q.chapter}.html`) ? [q.quote] : [],
  );
  res.end(`<main>${words.join("\n")}</main>`);
});
await new Promise((r) => server.listen(0, "127.0.0.1", r));
server.unref();
const real = fetch;
globalThis.fetch = (url, o) => real(`http://127.0.0.1:${server.address().port}/?u=${encodeURIComponent(url)}`, o);
JS

# run EVENT [FAULT]: sets OUT and CODE. No saved pages, and no wait between tries.
run() {
  rm -rf "$COPY/.cache"
  CODE=0
  OUT="$(COPY="$COPY" FAULT="${2:-}" GITHUB_EVENT_NAME="$1" GITHUB_ACTIONS='' CHECK_GUIDE_WAIT_MS=0 \
    node --import="file://$E2E_TMP/fake.mjs" "$COPY/scripts/check-guide.mjs" 2>&1)" || CODE=$?
}
exits() { [ "$CODE" -eq "$1" ] || fail "exit $CODE, not $1"; }

SITE=ola.org/en/members
PAGE="https://www.$SITE/all/marit-stiles"
run pull_request; exits 0; lacks "NOT CHECKED" "not checked"
run pull_request "$SITE 403 1"; exits 0; lacks "NOT CHECKED"
for status in 403 429 503; do
  run pull_request "$SITE $status"; exits 0
  has "NOT CHECKED: $PAGE (HTTP $status)" "1 not checked" " 0 problem(s)"
done
run schedule "$SITE 403"; exits 3; has "NOT CHECKED: $PAGE"
run pull_request "canadas-history.html 503"; exits 0; has "NOT CHECKED: https://www.canada.ca"
for event in pull_request schedule; do
  for status in 404 410; do
    run "$event" "$SITE $status"; exits 1; has "✗ $PAGE: HTTP $status"
  done
  run "$event" "canadas-history.html 404"; exits 1; has "canadas-history.html: HTTP 404"
  run "$event" "$SITE wrong-words"; exits 1; has "is not on $PAGE"
  run "$event" "canadas-history.html wrong-words"; exits 1; has "quote not in canadas-history"
done
echo "ok US-04 unreachable"
