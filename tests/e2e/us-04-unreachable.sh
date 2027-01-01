#!/usr/bin/env bash
# US-04 (error): a website that refuses is "not checked", and an old question there does not stop a
# pull request. A new or changed question there does, and so do more than 20 questions, no network,
# a dead page or a missing quote. A robot's waiting page is a refusal. On a push to main, a changed
# row that the pull request read may stay not checked. The real script runs on a copy, against a
# local fake server.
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

# Every fetch goes to a server on this computer. A page holds all the words that the questions quote.
# FAULT="<words in an address> <answer> [tries]": that address answers so, for that many tries.
# Each request is printed as "ASKED <address>", so the output shows the order.
# CHANGED="<words in an address>": that page never holds its words. PAD=1: 200 KB comes first.
cat > "$E2E_TMP/fake.mjs" <<'JS'
import fs from "node:fs";
import http from "node:http";
const dir = `${process.env.COPY}/web/src/exam/questions`;
const all = fs.readdirSync(dir).flatMap((f) => JSON.parse(fs.readFileSync(`${dir}/${f}`, "utf8")));
const facts = [...all, ...all.map((q) => q.now), ...all.map((q) => q.also)].filter(Boolean);
const words = (url) => facts.flatMap((q) =>
  q.source === url ? (q.proof ?? []) : q.chapter && url.endsWith(`/${q.chapter}.html`) ? [q.quote] : [],
).join("<p>"); // One entry each: a sign in one must not be read as another's.
let [part, answer, tries] = (process.env.FAULT ?? "").split(" ");
const seen = new Map(); // how often each address was asked
const page = (title, text) => `<title>${title}</title><main>${text}</main>`;
const waiting = (text = "other words") => page("One moment, please...", text);
let left = Number(tries ?? Infinity);
const server = http.createServer((req, res) => {
  const url = new URL(req.url, "http://fake").searchParams.get("u");
  const n = (seen.get(url) ?? 0) + 1;
  seen.set(url, n);
  if (process.env.CHANGED && url.includes(process.env.CHANGED)) return res.end(page("Changed", "other words"));
  if (part && url.includes(part) && left-- > 0) {
    if (answer === "waiting") return res.end(waiting());
    if (answer === "waiting-empty") return res.end(waiting(""));
    if (answer === "waiting-words") return res.end(waiting(words(url)));
    if (answer === "like-waiting") return res.end(page("One moment, please... | Members", "other words"));
    if (answer === "body-waiting") return res.end(page("Members", "One moment, please..."));
    if (answer === "odd-then-waiting") return res.end(n === 1 ? page("Changed", "other words") : waiting());
    if (answer === "two-odd") return res.end(page(n === 1 ? "First" : "Last", "other words"));
    if (answer === "odd-then-empty") return res.end(n === 1 ? page("Earlier", "other words") : "<main></main>");
    // Odd at once, then the right page after 3 s. "slow-third": odd twice first.
    if (answer === "slow-second" || answer === "slow-third") {
      if (n <= (answer === "slow-second" ? 1 : 2)) return res.end(page("Busy", "other words"));
      return void setTimeout(() => res.end(page("Right", words(url))), 3000).unref();
    }
    if (answer === "silent") return req.socket.destroy();
    if (answer === "empty") return res.end("<main></main>");
    if (answer === "unreadable") return res.end("<main>&#99999999999;</main>");
    if (answer === "odd-then-silent") {
      answer = "silent"; // Every later try.
      return res.end("<title>Busy</title><main>other words</main>");
    }
    if (answer === "changed") return res.end(`<title>Members</title><main>${words(url).replaceAll("New Democratic", "Liberal")}</main>`);
    if (answer !== "wrong-words") return res.writeHead(Number(answer)).end();
    return res.end("<title>Please wait</title><main>other words</main>");
  }
  res.end(`<main>${words(url)}</main>`);
});
await new Promise((r) => server.listen(0, "127.0.0.1", r));
server.unref();
const real = fetch;
if (process.env.PAD) process.stdout.write(`${"PAD ".repeat(25)}\n`.repeat(2000));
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
BASE_SHA="$(g rev-parse HEAD)"

# guide: the script on the copy, with the fake websites. EVENT and FAULT come from the caller.
guide() {
  COPY="$COPY" FAULT="$FAULT" CHANGED="${CHANGED:-}" PAD="${PAD:-}" GITHUB_EVENT_NAME="$EVENT" \
    GITHUB_EVENT_PATH="${EVENT_PATH:-}" GITHUB_ACTIONS="${ACTIONS:-}" CHECK_GUIDE_WAIT_MS="${WAIT:-0}" \
    CHECK_GUIDE_AGAIN_MS="${AGAIN:-60000}" CHECK_GUIDE_LIMIT_MS="${LIMIT:-480000}" \
    GITHUB_REF="${REF:-refs/heads/main}" CHECK_PROVEN="${PROVEN:-}" \
    node --import="file://$ROOT/tests/e2e/pin.mjs" --import="file://$E2E_TMP/${FAKE:-fake}.mjs" "$COPY/scripts/check-guide.mjs" ${TOPIC:-} 2>&1
}
# run EVENT [FAULT]: sets OUT and CODE. No saved pages (unless KEEP=1), and no wait between tries.
# SLOW=<seconds>: the output goes into a pipe that is read only after that long.
run() {
  [ "${KEEP:-}" = 1 ] || rm -rf "$COPY/.cache"
  CODE=0
  local EVENT="$1" FAULT="${2:-}"
  if [ -n "${SLOW:-}" ]; then
    OUT="$(guide | { sleep "$SLOW"; cat; })" || CODE=$?
  else
    OUT="$(guide)" || CODE=$?
  fi
}
exits() { [ "$CODE" -eq "$1" ] || fail "exit $CODE, not $1"; }
asked() { grep -c "^ASKED $1" <<<"$OUT" || true; }

ALL="$(jq -s 'map(length) | add' "$COPY"/web/src/exam/questions/*.json)"
SITE=ola.org/en/members
PAGE="https://www.$SITE/all/marit-stiles"
CANADA=https://www.canada.ca

run pull_request; exits 0; lacks "NOT CHECKED" "not checked"; has "$ALL of $ALL questions"
[ -z "$(grep "^ASKED" <<<"$OUT" | sort | uniq -d)" ] || fail "a page was asked twice"

# No second page for a question from the Governor General's list: NOT CHECKED, never "found".
# A pull request that takes one away does not pass.
jq 'map(if .id == "lieutenant-governor-manitoba" then del(.also) else . end)' "$E2E_TMP/seeded.json" \
  > "$COPY/web/src/exam/questions/office.json"
run pull_request; exits 3
has "NOT CHECKED: office/lieutenant-governor-manitoba: no second official page" "$((ALL - 1)) of $ALL questions" \
  "1 not checked" "office/lieutenant-governor-manitoba is new or changed"
lacks "::warning"
ACTIONS=true run pull_request; exits 3
has "::warning title=check-guide::NOT CHECKED: office/lieutenant-governor-manitoba: no second official page"
g commit -qam one-source
g update-ref refs/remotes/origin/main HEAD
run pull_request; exits 0; has "NOT CHECKED: office/lieutenant-governor-manitoba" "1 not checked"
g reset -q --hard "$BASE_SHA"
g update-ref refs/remotes/origin/main "$BASE_SHA"
cp "$E2E_TMP/seeded.json" "$COPY/web/src/exam/questions/office.json"
# The Saskatchewan legislative library's list can be late too.
jq 'map(if .id == "leader-opposition-nova-scotia" then del(.also) else . end)' "$E2E_TMP/seeded.json" \
  > "$COPY/web/src/exam/questions/office.json"
run pull_request; exits 3
has "NOT CHECKED: office/leader-opposition-nova-scotia: no second official page" "1 not checked"
cp "$E2E_TMP/seeded.json" "$COPY/web/src/exam/questions/office.json"

# 3 tries: 2 refusals are enough to pass, 3 are not.
run pull_request "$SITE 403 2"; exits 0; lacks "NOT CHECKED"
[ "$(asked "$PAGE")" -eq 3 ] || fail "asked $(asked "$PAGE") times, not 3"
run pull_request "$SITE 403 3"; exits 0; has "NOT CHECKED: $PAGE (HTTP 403)"

# An old question on a refused page: a warning, and it is not counted as found.
for status in 403 429 503; do
  for event in pull_request push ""; do
    run "$event" "$SITE $status"; exits 0
    has "NOT CHECKED: $PAGE (HTTP $status)" "$((ALL - 1)) of $ALL questions" "1 not checked" " 0 problem(s)"
    lacks "::warning"
  done
done
ACTIONS=true run pull_request "$SITE 403"; exits 0; has "::warning title=check-guide::NOT CHECKED: $PAGE (HTTP 403)"
run schedule "$SITE 403"; exits 3; has "NOT CHECKED: $PAGE"

# A silent site is not asked again. Each line is printed at once, before the next site is asked.
run push "www.canada.ca 503"; exits 3
[ "$(asked "$CANADA")" -eq 3 ] || fail "asked canada.ca $(asked "$CANADA") times, not 3"
has "NOT CHECKED: $CANADA" "more than the limit of 20"
first="$(grep -n "^NOT CHECKED: $CANADA" <<<"$OUT" | head -1 | cut -d: -f1)"
last="$(grep -n "^ASKED " <<<"$OUT" | tail -1 | cut -d: -f1)"
[ "$first" -lt "$last" ] || fail "NOT CHECKED was printed only after all downloads"

# The limit holds in every run, also with old questions only.
for event in pull_request push ""; do
  run "$event" "canadas-history.html 503"; exits 3; has "more than the limit of 20" " 0 problem(s)"
done

# No network fails, also with saved guide pages and old saved official pages.
run pull_request; exits 0
find "$COPY/.cache/official" -type f -exec touch -t 202001010000 {} +
for event in pull_request push ""; do
  KEEP=1 FAKE=offline run "$event"; exits 3; has "no site answered"
done

# One silent site is not "no network", also when every other page is saved and nothing else is asked.
run pull_request; exits 0
grep -lr "Leader, New Democratic Party of Ontario" "$COPY/.cache/official" | xargs rm -f
for event in pull_request push "" schedule; do
  KEEP=1 run "$event" "$SITE silent"
  if [ "$event" = schedule ]; then exits 3; else exits 0; fi
  has "NOT CHECKED: $PAGE" "1 not checked"; lacks "no site answered"
done
# The same saved pages with no network: the other sites are asked, and none answers.
for event in pull_request push ""; do
  KEEP=1 FAKE=offline run "$event"; exits 3; has "NOT CHECKED: $PAGE" "no site answered"
done

# A login page answers every address with HTTP 200. That run fails. The next one, on a healthy
# network with the saved pages kept, asks those pages again and passes.
run pull_request "http wrong-words"; exits 1; has "quote not in canadas-history" "is not on $PAGE"
KEEP=1 run pull_request; exits 0; lacks "NOT CHECKED" "is not on"; has "$ALL of $ALL questions"
[ -z "$(grep "^ASKED" <<<"$OUT" | sort | uniq -d)" ] || fail "a page was asked twice"
# Words that a site really removed still fail, and a saved copy that lacks them stays a failure
# when the site is silent: never "not checked".
run pull_request "$SITE wrong-words"; exits 1
KEEP=1 run pull_request "$SITE wrong-words"; exits 1; has "is not on $PAGE"
[ "$(asked "$PAGE")" -eq 3 ] || fail "asked $(asked "$PAGE") times, not 3"
KEEP=1 run pull_request "$SITE silent"; exits 1; has "is not on $PAGE"; lacks "NOT CHECKED"

# One odd answer (HTTP 200 without the fact) is asked again. Only that page, and it then passes.
run pull_request "$SITE wrong-words 1"; exits 0; lacks "NOT CHECKED" "is not on"; has "$ALL of $ALL questions"
[ "$(asked "$PAGE")" -eq 2 ] || fail "asked $(asked "$PAGE") times, not 2"
[ "$(grep "^ASKED" <<<"$OUT" | sort | uniq -d)" = "ASKED $PAGE" ] || fail "another page was asked twice"
run pull_request "canadas-history.html wrong-words 1"; exits 0; has "$ALL of $ALL questions"
run pull_request "$SITE empty 1"; exits 0; has "$ALL of $ALL questions"
# A fact that is missing on every try fails, and says what was read, once for each page.
for fault in wrong-words changed; do
  title="Please wait"
  [ "$fault" = wrong-words ] || title=Members
  run pull_request "$SITE $fault"; exits 1; lacks "NOT CHECKED"
  has "is not on $PAGE" "read $PAGE: 3 tries; last answer: " " bytes, title \"$title\", from "
  [ "$(grep -c "bytes, title" <<<"$OUT")" -eq 1 ] || fail "the page note was not printed once"
  [ "$(asked "$PAGE")" -eq 3 ] || fail "asked $(asked "$PAGE") times, not 3"
done
run pull_request "canadas-history.html wrong-words"; exits 1
has "quote not in canadas-history" "canadas-history.html: 3 tries; last answer: " "title \"Please wait\""
# The last answer is the one described. An earlier one with words is still named.
run pull_request "$SITE two-odd"; exits 1; has "read $PAGE: 3 tries" "title \"Last\""; lacks "title \"First\""
run pull_request "$SITE odd-then-empty"; exits 1
has "✗ $PAGE: an empty page" "an earlier answer had words: " "title \"Earlier\""
# An odd answer and then silence is still a missing fact: never "not checked".
run pull_request "$SITE odd-then-silent"; exits 1; lacks "NOT CHECKED"
has "read $PAGE: 3 tries; last answer: " "title \"Busy\"" "; later tries failed: "

# The time for asking again is one limit for the whole run. With none left, one try fails.
AGAIN=0 run pull_request "$SITE wrong-words 1"; exits 1; has "read $PAGE: 1 try; "
# Waits of 1 s and 2 s count, and the first odd page leaves 1.5 s of 4.5 s: the next gets one more
# try, the one after it none.
WAIT=1000 AGAIN=4500 run pull_request "canadas- wrong-words"; exits 1
has "canadas-history.html: 3 tries" "canadas-economy.html: 2 tries" "canadas-regions.html: 1 try"
# A request is cut when the time is used up: the right page that comes too late does not count.
AGAIN=500 run pull_request "$SITE slow-second"; exits 1; has "is not on $PAGE" "; later tries failed: "
# Our own cut does not make the site "silent": another page of it is still asked, and its changed
# fact fails, also in a run of one topic.
AGAIN=500 TOPIC=economy CHANGED=canadas-economy.html run pull_request "canadas-history.html slow-third"
exits 1; has "quote not in canadas-economy"; lacks "NOT CHECKED"

# A robot's waiting page (HTTP 200, known whole title, words missing) is a refusal: asked 3 times,
# then NOT CHECKED. It never passes for a page that was read.
WAITING='a waiting page, title "One moment, please..."'
for fault in waiting waiting-empty; do
  run pull_request "$SITE $fault"; exits 0
  has "NOT CHECKED: $PAGE ($WAITING)" "$((ALL - 1)) of $ALL questions" "1 not checked" " 0 problem(s)"
  lacks "is not on" "an empty page"
  [ "$(asked "$PAGE")" -eq 3 ] || fail "asked $(asked "$PAGE") times, not 3"
done
ACTIONS=true run pull_request "$SITE waiting"; exits 0; has "::warning title=check-guide::NOT CHECKED: $PAGE"
run schedule "$SITE waiting"; exits 3; has "the weekly run needs every page"
run pull_request "www.canada.ca waiting"; exits 3; has "more than the limit of 20" " 0 problem(s)"
[ "$(asked "$CANADA")" -eq 3 ] || fail "asked canada.ca $(asked "$CANADA") times, not 3"
run pull_request "http waiting"; exits 3; has "no page could be read"
# Waiting, then the page: it passes. A page that holds its words is read, whatever its title.
run pull_request "$SITE waiting 2"; exits 0; lacks "NOT CHECKED" "is not on"; has "$ALL of $ALL questions"
run pull_request "$SITE waiting-words"; exits 0; lacks "NOT CHECKED"; has "$ALL of $ALL questions"
[ "$(asked "$PAGE")" -eq 1 ] || fail "asked $(asked "$PAGE") times, not 1"
# A title that only contains the words, or words in the body, is still a wrong answer.
for fault in like-waiting body-waiting; do
  run pull_request "$SITE $fault"; exits 1; has "is not on $PAGE"; lacks "NOT CHECKED"
done
# A real page without the words, then a waiting page: the problem stays.
run pull_request "$SITE odd-then-waiting"; exits 1; lacks "NOT CHECKED"
has "is not on $PAGE" 'title "Changed"' "; later tries failed: $WAITING"
# A saved copy, as with a refusal: the copy stays, and so does its problem.
run pull_request "$SITE wrong-words"; exits 1
KEEP=1 run pull_request "$SITE waiting"; exits 1
has "is not on $PAGE" "from the saved copy; the site was not read now: $WAITING"

# A slow reader gets every line: each problem and the last line. So does the time-limit stop.
PAD=1 SLOW=3 run pull_request "http wrong-words"; exits 1
total="$(sed -n 's/.* questions have their quote found.* \([0-9][0-9]*\) problem(s)$/\1/p' <<<"$OUT")"
[ -n "$total" ] || fail "the last line was lost"
[ "$(grep -c "^✗" <<<"$OUT")" -eq "$total" ] || fail "problem lines were lost"
PAD=1 SLOW=1 LIMIT=500 run pull_request "canadas-history.html slow-second"; exits 3; has "Nothing counts as checked"
# A reader that never reads does not keep a run alive past its limit.
rm -rf "$COPY/.cache"
SEEN="$(EVENT=pull_request FAULT="canadas-history.html slow-second" PAD=1 LIMIT=500
  { guide; echo "$?" > "$E2E_TMP/ended"; } | { sleep 6; cat "$E2E_TMP/ended" 2>/dev/null || true; })"
[ "$SEEN" = 3 ] || fail "the stopped run did not end with 3 while nobody read: $SEEN"

# A dead page, a wrong quote, an empty or unreadable page: always a problem.
for event in pull_request schedule; do
  for status in 404 410; do
    run "$event" "$SITE $status"; exits 1; has "✗ $PAGE: HTTP $status"; lacks "not checked"
  done
  run "$event" "canadas-history.html 404"; exits 1; has "canadas-history.html: HTTP 404"; lacks "not checked"
  run "$event" "$SITE wrong-words"; exits 1; has "is not on $PAGE"
  run "$event" "canadas-history.html wrong-words"; exits 1; has "quote not in canadas-history"
done
run pull_request "$SITE unreadable"; exits 1; has "✗ $PAGE: cannot be read"; lacks "NOT CHECKED"
run pull_request "$SITE empty"; exits 1; has "✗ $PAGE: an empty page"
[ -z "$(find "$COPY/.cache" -type f -empty)" ] || fail "an empty page was saved"

# A new "checked" date says that someone looked. With the page refused, nobody did.
OFFICE="$COPY/web/src/exam/questions/office.json"
cp "$OFFICE" "$E2E_TMP/same.json"
jq '($ENV.PIN_DAY | strptime("%Y-%m-%d") | mktime) as $now
  | ($now | strftime("%Y-%m-%d")) as $today | ($now - 86400 | strftime("%Y-%m-%d")) as $yesterday
  | map(.checked = if .checked == $today then $yesterday else $today end)' "$E2E_TMP/same.json" > "$OFFICE"
run pull_request "$SITE 403"; exits 3; has "new or changed" "office/party-official-opposition-ontario"
run pull_request; exits 0
cp "$E2E_TMP/same.json" "$OFFICE"

# A new or changed question whose page was not read must not pass.
jq 'map(if .id == "party-official-opposition-ontario" then .proof = ["Leader of the Official Opposition of Ontario: New Democratic Party, since 1492"] else . end)' \
  "$OFFICE" > "$E2E_TMP/office.json"
cp "$E2E_TMP/office.json" "$OFFICE"
for event in pull_request push ""; do
  for fault in 403 waiting; do
    run "$event" "$SITE $fault"; exits 3; has "new or changed" "office/party-official-opposition-ontario" "$PAGE"
  done
done
run pull_request; exits 0; lacks "new or changed"
# In CI the base is the commit that the event names, not origin/main.
printf '{"pull_request":{"base":{"sha":"%s"}}}' "$BASE_SHA" > "$E2E_TMP/event.json"
g add web
g commit -qm changed
g update-ref refs/remotes/origin/main HEAD
EVENT_PATH="$E2E_TMP/event.json" run pull_request "$SITE 403"; exits 3; has "new or changed"
# No base to compare with: never guess.
printf '{"pull_request":{"base":{"sha":"%040d"}}}' 1 > "$E2E_TMP/event.json"
EVENT_PATH="$E2E_TMP/event.json" run pull_request "$SITE 403"; exits 3; has "cannot read the base"

# A push to main, where the pull request of the push read a changed row: CI gives that pull
# request's last commit as CHECK_PROVEN. A refusal of the row then passes, and says so.
g reset -q --hard "$BASE_SHA"
g update-ref refs/remotes/origin/main "$BASE_SHA"
# commit_of: the question files as they are now, as a commit beside main. Then main is restored.
commit_of() {
  g commit -qam head
  g rev-parse HEAD
  g reset -q --hard "$BASE_SHA"
}
# recheck ID...: a new "checked" date, so the row's claim changes.
recheck() {
  jq --args '($ENV.PIN_DAY | strptime("%Y-%m-%d") | mktime) as $now
  | ($now | strftime("%Y-%m-%d")) as $today | ($now - 86400 | strftime("%Y-%m-%d")) as $yesterday
    | map(if IN(.id; $ARGS.positional[]) then .checked = (if .checked == $today then $yesterday else $today end)
      else . end)' "$@" < "$OFFICE" > "$E2E_TMP/rechecked.json"
  cp "$E2E_TMP/rechecked.json" "$OFFICE"
}
cp "$E2E_TMP/office.json" "$OFFICE"
HEAD_SHA="$(commit_of)"
sed 's/since 1492/since 1500/' "$E2E_TMP/office.json" > "$OFFICE"
OTHER_SHA="$(commit_of)"
g branch pr-head "$HEAD_SHA"
cp "$E2E_TMP/office.json" "$OFFICE" # what main holds after the merge
ROW=office/party-official-opposition-ontario
NOW="NOT CHECKED NOW, read in the pull request:"
for fault in 403 503 silent waiting; do
  PROVEN="$HEAD_SHA" run push "$SITE $fault"; exits 0
  has "$NOW $ROW" "1 not checked" " 0 problem(s)"; lacks "STOP:" "::warning"
done
ACTIONS=true PROVEN="$HEAD_SHA" run push "$SITE 403"; exits 0; has "::warning title=check-guide::$NOW $ROW"
# No proof: none found, another claim at that commit, a commit that is not there, or not a commit id.
for proof in "" "$BASE_SHA" "$OTHER_SHA" "$(printf '%040d' 1)" pr-head "--full-tree"; do
  PROVEN="$proof" run push "$SITE 403"; exits 3; has "$ROW is new or changed"; lacks "$NOW"
done
# Only a push to main. A pull request with the variable set still stops.
for event in pull_request merge_group workflow_dispatch schedule ""; do
  PROVEN="$HEAD_SHA" run "$event" "$SITE 403"; exits 3; has "$ROW is new or changed"; lacks "$NOW"
done
REF=refs/heads/other PROVEN="$HEAD_SHA" run push "$SITE 403"; exits 3; lacks "$NOW"
# A proof excuses nothing else: a wrong answer, a dead page, no network, no base to compare with.
PROVEN="$HEAD_SHA" run push "$SITE wrong-words"; exits 1; has "is not on $PAGE"
PROVEN="$HEAD_SHA" run push "$SITE 404"; exits 1; has "$PAGE: HTTP 404"
PROVEN="$HEAD_SHA" FAKE=offline run push; exits 3; has "no page could be read"
printf '{"before":"%040d"}' 1 > "$E2E_TMP/event.json"
EVENT_PATH="$E2E_TMP/event.json" PROVEN="$HEAD_SHA" run push "$SITE 403"; exits 3; has "cannot read the base"
# Row by row: two rows on one page, and the pull request read only one of them.
cp "$E2E_TMP/seeded.json" "$OFFICE"
recheck premier-quebec
ONE_SHA="$(commit_of)"
recheck premier-quebec leader-opposition-quebec
PROVEN="$ONE_SHA" run push "assnat.qc.ca 403"; exits 3
has "$NOW office/premier-quebec" "office/leader-opposition-quebec is new or changed"
lacks "office/premier-quebec is new or changed" "$NOW office/leader-opposition-quebec"
# A row with no second page was not read by anyone: a refusal of its page does not excuse it.
lone() {
  jq 'map(if .id == "lieutenant-governor-quebec" then del(.also) else . end)' "$E2E_TMP/seeded.json" > "$OFFICE"
}
lone
LONE_SHA="$(commit_of)"
lone
PROVEN="$LONE_SHA" run push "gg.ca/en/node/94 403"; exits 3
has "office/lieutenant-governor-quebec is new or changed"; lacks "$NOW office/lieutenant-governor-quebec"
# Proven rows still count in the limit of 20.
g reset -q --hard "$BASE_SHA"
regions() {
  for f in "$COPY"/web/src/exam/questions/*.json; do
    jq 'map(if .chapter == "canadas-regions" then .quote += " " else . end)' "$f" > "$E2E_TMP/regions.json"
    cp "$E2E_TMP/regions.json" "$f"
  done
}
regions
MANY_SHA="$(commit_of)"
regions
PROVEN="$MANY_SHA" run push "canadas-regions.html 403"; exits 3
has "$NOW " "more than the limit of 20"; lacks "is new or changed"
# A page that may say the holder has left: NOT CHECKED with a warning, never counted, and no red main.
g reset -q --hard "$BASE_SHA"
jq 'map(if .id == "mayor-toronto" then .proof += [.answers[0] + " resigned"] else . end)' "$E2E_TMP/seeded.json" > "$OFFICE"
g commit -qam soft
SOFT_SHA="$(g rev-parse HEAD)"
g update-ref refs/remotes/origin/main HEAD
DOUBT="NOT CHECKED: office/mayor-toronto: the page may say"
for event in pull_request push ""; do
  run "$event"; exits 0; has "$DOUBT" "$((ALL - 1)) of $ALL questions" "1 not checked" " 0 problem(s)"; lacks "::warning"
done
ACTIONS=true run pull_request; exits 0; has "::warning title=check-guide::$DOUBT"
# A pull request that brings such a row in stops. The push of a merged one passes when it was read.
g update-ref refs/remotes/origin/main "$BASE_SHA"
run pull_request; exits 3; has "office/mayor-toronto is new or changed"
PROVEN="$SOFT_SHA" run push; exits 0; has "$NOW office/mayor-toronto"
g reset -q --hard "$BASE_SHA"
g update-ref refs/remotes/origin/main "$BASE_SHA"
echo "ok US-04 unreachable"
