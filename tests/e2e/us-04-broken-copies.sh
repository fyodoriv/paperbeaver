#!/usr/bin/env bash
# US-04 (error): mutation testing of the guide check. Each case passes on the real script. Then one
# named mistake is made in a copy of the script (tests/e2e/broken-copies.mjs), and the case must fail.
set -euo pipefail
source "$(dirname "$0")/lib.sh"
COPY="$E2E_TMP/copy"
mkdir -p "$COPY/web/src/exam"
cp -R "$ROOT/scripts" "$COPY/"
cp -R "$ROOT/web/src/exam/questions" "$COPY/web/src/exam/"
pin_rows "$COPY"
# Every question from a list that can be late gets a made-up second page in the copy, so the
# counts below do not move with the data. "A second page is missing" is made on purpose.
jq 'map(if (.source == "https://www.gg.ca/en/node/94" or (.source | contains("premiers-of-canada"))) and (.also | not)
  then .also = { source: "https://www.gg.ca/en/governor-general", proof: .proof } else . end)' \
  "$COPY/web/src/exam/questions/office.json" > "$E2E_TMP/seeded.json"
cp "$E2E_TMP/seeded.json" "$COPY/web/src/exam/questions/office.json"
cp -R "$COPY/scripts" "$E2E_TMP/good-scripts"

# A fake of every website: a page holds all the words that the questions quote now.
# FAULT="<words in an address>": those addresses answer 503. HANG=1: the first answer takes 3 s.
cat > "$E2E_TMP/fake.mjs" <<'JS'
import fs from "node:fs";
const dir = `${process.env.COPY}/web/src/exam/questions`;
const all = fs.readdirSync(dir).flatMap((f) => JSON.parse(fs.readFileSync(`${dir}/${f}`, "utf8")));
const facts = [...all, ...all.map((q) => q.now), ...all.map((q) => q.also)].filter(Boolean);
let hang = Boolean(process.env.HANG);
globalThis.fetch = async (url) => {
  if (hang) {
    hang = false;
    await new Promise((r) => setTimeout(r, 3000));
  }
  if (process.env.FAULT && url.includes(process.env.FAULT)) return new Response(null, { status: 503 });
  const words = facts.flatMap((q) =>
    q.source === url ? (q.proof ?? []) : q.chapter && url.endsWith(`/${q.chapter}.html`) ? [q.quote] : [],
  );
  return new Response(`<main>${words.join("\n")}</main>`);
};
JS

unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE
g() { git -C "$COPY" -c user.name=t -c user.email=t@example.com -c commit.gpgsign=false -c core.hooksPath=/dev/null "$@"; }
g init -q
g add web scripts
g commit -qm base
BASE_SHA="$(g rev-parse HEAD)"

# run [FAULT]: sets OUT and CODE. EVENT, EVENT_PATH, CHECK_BASE, HANG and LIMIT come from the case.
run() {
  rm -rf "$COPY/.cache"
  CODE=0
  OUT="$(COPY="$COPY" FAULT="${1:-}" GITHUB_EVENT_NAME=pull_request GITHUB_ACTIONS="${ACTIONS:-}" GITHUB_EVENT_PATH="${EVENT_PATH:-}" \
    CHECK_BASE="${CHECK_BASE:-}" HANG="${HANG:-}" CHECK_GUIDE_LIMIT_MS="${LIMIT:-60000}" CHECK_GUIDE_WAIT_MS=0 \
    node --import="file://$ROOT/tests/e2e/pin.mjs" --import="file://$E2E_TMP/fake.mjs" "$COPY/scripts/check-guide.mjs" 2>&1)" || CODE=$?
}
# stops WORDS...: the run fails as "cannot pass" and says these words. Returns 1 when it does not.
stops() {
  [ "$CODE" -eq 3 ] || return 1
  local n
  for n in "$@"; do [[ "$OUT" == *"$n"* ]] || return 1; done
}
# change FILE JQ: one question file of the copy, changed.
change() { jq "$2" "$COPY/web/src/exam/questions/$1.json" > "$E2E_TMP/new.json" && cp "$E2E_TMP/new.json" "$COPY/web/src/exam/questions/$1.json"; }

QUOTE_ID="$(jq -r '.[0].id' "$COPY/web/src/exam/questions/economy.json")"
NOW_ID="$(jq -r '[.[] | select(.now.source | . != null and contains("ourcommons.ca"))][0].id' "$COPY/web/src/exam/questions/elections.json")"
[ "$NOW_ID" != null ] || fail "no question has a 'now' note from ourcommons.ca"

# A changed quote. The case needs the words "new or changed": the limit alone is not enough.
new_quote() { change economy '.[0].quote += " "'; }
case_quote() { new_quote; run canadas-economy.html; stops "economy/$QUOTE_ID is new or changed"; }
# The quote's chapter moved, and nothing else.
case_chapter() {
  change economy '.[0].chapter = "canadas-history"'
  run canadas-history.html
  stops "economy/$QUOTE_ID is new or changed"
}
# The second page must name the holder, also when its words are on the page.
case_second_name() {
  change office 'map(if .id == "lieutenant-governor-manitoba" then .also.proof = ["Lieutenant Governor of Manitoba"] else . end)'
  run
  [ "$CODE" -eq 1 ] && [[ "$OUT" == *"office/lieutenant-governor-manitoba: no proof names"* ]]
}
# One proof line of one office row, changed. The fake page holds the new words too.
premier() { change office "map(if .id == \"premier-alberta\" then $1 else . end)"; }
refused() { [ "$CODE" -eq 1 ] && [[ "$OUT" == *"office/premier-alberta: $1"* ]]; }
# "Deputy Premier" is another office.
case_other_office() {
  premier '.proof |= map(gsub("Premier"; "Deputy Premier"))'
  run
  refused "no proof names"
}
# A name inside a longer name is another person.
case_longer_name() {
  premier '.answers[0] as $n | .proof |= map(gsub($n; "Mary " + $n))'
  run
  refused "no proof names"
}
# The old proof line stays on a page that says the holder has left.
case_left() {
  premier '.proof += ["Former Premier " + .answers[0]]'
  run
  refused "the page says"
}
# The second page is read for a departure too.
case_second_left() {
  change office 'map(if .id == "lieutenant-governor-manitoba" then .also.proof += ["Former Lieutenant Governor " + .answers[0]] else . end)'
  run
  [ "$CODE" -eq 1 ] && [[ "$OUT" == *"office/lieutenant-governor-manitoba: the page says"* ]]
}
# A lone row from a late list shows as a warning on the run page.
case_lone_warning() {
  change office 'map(if .id == "leader-opposition-nova-scotia" then del(.also) else . end)'
  ACTIONS=true run
  [[ "$OUT" == *"::warning title=check-guide::NOT CHECKED: office/leader-opposition-nova-scotia"* ]]
}
# The words quoted from a page that may say the holder left can hold an IP address.
case_quoted_ip() {
  premier '.proof += [.answers[0] + " resigned at 203.0.113.7"]'
  run
  [[ "$OUT" == *"the page may say"* && "$OUT" != *"203.0.113.7"* ]]
}
# A range of years that ends this year may be over.
case_this_year() {
  premier ".proof += [.answers[0] + \" (2019 - ${PIN_DAY%%-*})\"]"
  run
  [[ "$OUT" == *"office/premier-alberta: the page may say"* ]]
}
# The library's list alone proves nothing.
case_library() {
  change office 'map(if .id == "leader-opposition-nova-scotia" then del(.also) else . end)'
  run
  stops "the Saskatchewan legislative library's list can be months late"
}
case_source() {
  change office 'map(if .id == "lieutenant-governor-ontario" then .source += "?v=2" else . end)'
  run lgontario.ca
  stops "office/lieutenant-governor-ontario is new or changed"
}
case_now() {
  change elections "map(if .id == \"$NOW_ID\" then .now.checked = \"2026-01-01\" else . end)"
  run ourcommons.ca
  stops "elections/$NOW_ID is new or changed"
}
# A refused "now" page: its question is not checked, although its chapter was read.
case_now_page() {
  run ourcommons.ca
  local n
  n="$(cat "$COPY"/web/src/exam/questions/*.json | jq -s 'add | map(select((.source // "") + (.now.source // "") | contains("ourcommons.ca"))) | length')"
  [ "$CODE" -eq 0 ] && [[ "$OUT" == *", $n not checked"* ]]
}
# A refused second page: its question is not checked, although the Governor General's list was read.
case_second_source() {
  run manitobalg.ca
  [ "$CODE" -eq 0 ] && [[ "$OUT" == *", 1 not checked"* ]]
}
# canadas-regions is a late chapter: a refusal there leaves more than 20 and fewer than 200 unread.
case_limit() { run canadas-regions.html; stops "more than the limit of 20"; }
# The change is on origin/main, and the event still names the commit before it.
on_main() {
  new_quote
  g commit -qam changed
  g update-ref refs/remotes/origin/main HEAD
}
case_before() {
  on_main
  printf '{"before":"%s"}' "$BASE_SHA" > "$E2E_TMP/event.json"
  EVENT_PATH="$E2E_TMP/event.json" run canadas-economy.html
  stops "is new or changed"
}
case_merge_group() {
  on_main
  printf '{"merge_group":{"base_sha":"%s"}}' "$BASE_SHA" > "$E2E_TMP/event.json"
  EVENT_PATH="$E2E_TMP/event.json" run canadas-economy.html
  stops "is new or changed"
}
# A bad question that reached main: CI names the last green commit, and it is still new.
case_green_main() {
  on_main
  CHECK_BASE="$BASE_SHA" run canadas-economy.html
  stops "is new or changed"
}
case_time_limit() {
  HANG=1 LIMIT=300 run
  stops "ran longer than" "Nothing counts as checked"
}

reset() {
  rm -rf "$COPY/scripts"
  cp -R "$E2E_TMP/good-scripts" "$COPY/scripts"
  g reset -q --hard "$BASE_SHA"
  g update-ref refs/remotes/origin/main "$BASE_SHA"
}
CAUGHT=0
for pair in quote:claim-without-quote source:claim-without-source now:claim-without-now \
  now_page:now-page-not-looked-at second_source:second-source-not-looked-at limit:limit-200 before:event-before-ignored \
  merge_group:merge-group-ignored green_main:green-main-ignored time_limit:no-time-limit \
  chapter:claim-without-chapter second_name:second-page-need-not-name other_office:other-office-counts \
  longer_name:longer-name-counts left:left-holder-not-looked-at library:library-list-not-late \
  second_left:left-second-page-not-looked-at lone_warning:lone-row-no-warning quoted_ip:quoted-words-not-masked \
  this_year:this-year-not-over; do
  case="${pair%%:*}" broken="${pair#*:}"
  reset
  "case_$case" || fail "the good check fails the case $case"
  reset
  node "$ROOT/tests/e2e/broken-copies.mjs" "$broken" "$COPY" || fail "cannot make the broken copy $broken"
  if "case_$case"; then fail "the broken copy '$broken' was not caught"; fi
  CAUGHT=$((CAUGHT + 1))
done
echo "ok US-04 broken copies: $CAUGHT of 20 caught"
