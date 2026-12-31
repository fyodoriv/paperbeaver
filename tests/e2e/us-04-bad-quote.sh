#!/usr/bin/env bash
# US-04 (error): a quote that is not in the guide is reported, so a made-up fact cannot pass.
set -euo pipefail
source "$(dirname "$0")/lib.sh"
cd "$ROOT"
OUT="$(node --input-type=module -e '
import { problems } from "./scripts/check-guide.mjs";
const q = { id: "made-up", q: "Which answer is made up?", answers: ["a1", "b2", "c3", "d4"],
  why: "A synthetic question for the test.", level: 1, chapter: "canadas-history",
  quote: "This sentence is not in the guide at all." };
console.log(problems("history", [q], { "canadas-history": "the real guide text" }).join("\n"));
')"
has "history/made-up: quote not in canadas-history"

# The same for an office holder: a site that is not official, an old date, words not on the page.
OUT="$(node --input-type=module -e '
import { problems, uncovered } from "./scripts/check-guide.mjs";
const q = { id: "holder", q: "Who is the Governor General of Canada?", answers: ["Nobody", "b2", "c3", "d4"],
  why: "A synthetic question for the test.", level: 1 };
const url = "https://www.gg.ca/en/governor-general";
const see = (name, x, pages) => console.log(name, problems("office", [{ ...q, ...x }], {}, pages, "2028-03-10").join(" + ") || "none");
see("made-up:", { source: "https://example.com", checked: "1999-01-01" });
const good = { source: url, checked: "2028-03-01", proof: ["Nobody, Governor General of Canada"] };
const page = { [url]: "nobody, governor general of canada" };
see("not-there:", good, { [url]: "someone else" });
see("good:", good, page);
see("wrong-name:", { ...good, answers: ["Ada Someone", "b2", "c3", "d4"] }, page);
const long = Array.from({ length: 8 }, (_, i) => ({ ...q, id: `long-${i}`, answers: ["the longest answer", "b", "c", "d"] }));
console.log(problems("history", long, {}).filter((x) => x.includes("longest")).join());
console.log("uncovered:", uncovered([[{ chapter: "canadas-history" }]]).length);
')"
has "official site, not https://example.com" "last checked on 1999-01-01" "needs proof" \
  'not-there: office/holder: "Nobody, Governor General of Canada" is not on' "good: none" \
  "wrong-name: office/holder: no proof names Ada Someone" \
  "the right answer is the longest in 8 of 8" "uncovered: 11"

# The Governor General's list can be months late: a second page must be a different one, and agree.
# A question with no second page at all is in us-04-unreachable.sh: it is NOT CHECKED.
OUT="$(node --input-type=module -e '
import { problems } from "./scripts/check-guide.mjs";
const list = "https://www.gg.ca/en/node/94";
const second = "https://manitobalg.ca/";
const q = { id: "holder", q: "Who is the Lieutenant Governor of Manitoba?", place: "manitoba", answers: ["Nobody", "b2", "c3", "d4"],
  why: "A synthetic question for the test.", level: 1, source: list, checked: "2028-03-01", proof: ["Nobody, Lieutenant Governor of Manitoba"] };
const also = { source: second, proof: ["Lieutenant Governor of Manitoba, Nobody"] };
const pages = { [list]: "nobody, lieutenant governor of manitoba", [second]: "lieutenant governor of manitoba, nobody" };
const see = (name, x, p = pages) => console.log(name, problems("office", [{ ...q, ...x }], {}, p, "2028-03-10").join(" + ") || "none");
see("same-page:", { also: { source: list, proof: q.proof } });
see("moved-on:", { also }, { ...pages, [second]: "lieutenant governor of manitoba, someone else" });
see("two-sources:", { also });
')"
has "same-page: office/holder: needs a second source" \
  'moved-on: office/holder: also: "Lieutenant Governor of Manitoba, Nobody" is not on' "two-sources: none"

# A new leader on the House of Assembly's own page must fail: a list by somebody else can be late.
# The Assembly's page need not say its province, so only its exact host, with or without www,
# counts as the place. A name that only starts or ends like it does not.
OUT="$(node --input-type=module -e '
import fs from "node:fs";
import { norm, problems } from "./scripts/check-guide.mjs";
const rows = JSON.parse(fs.readFileSync("web/src/exam/questions/office.json", "utf8"));
const row = rows.find((q) => q.id === "leader-opposition-newfoundland-and-labrador");
const own = "https://www.assembly.nl.ca/Members/OfficeHolders.aspx";
const said = (name) => `Leader of the Official Opposition – ${name}`;
// Every page of the row still says its old words. Only the Assembly page changes.
const pages = Object.fromEntries([row, row.also].filter(Boolean).map((x) => [x.source, norm(x.proof.join("\n"))]));
const see = (name, q, p) => console.log(`${name}: ${problems("office", [q], {}, p, q.checked).join(" + ") || "none"}`);
see("same-leader", row, { ...pages, [own]: norm(said(row.answers[0])) });
see("new-leader", row, { ...pages, [own]: norm(said("Ada Someone")) });
const hosts = ["assembly.nl.ca", "www.assembly.nl.ca", "assembly.nl.ca.example", "notassembly.nl.ca", "old.assembly.nl.ca", "gov.nl.ca"];
for (const host of hosts) {
  const source = `https://${host}/officers`;
  see(host, { ...row, source, proof: [said(row.answers[0])] }, { [source]: norm(said(row.answers[0])) });
}
')"
unplaced="no proof names Newfoundland and Labrador"
has "same-leader: none" \
  'new-leader: office/leader-opposition-newfoundland-and-labrador: "Leader of the Official Opposition – John Hogan" is not on https://www.assembly.nl.ca/' \
  $'\nassembly.nl.ca: none' $'\nwww.assembly.nl.ca: none'
for host in assembly.nl.ca.example notassembly.nl.ca old.assembly.nl.ca gov.nl.ca; do
  grep -q "^$host: .*$unplaced" <<<"$OUT" || fail "$host counted as the place"
done

# Every real office question: every wrong swap, made here from the data rows, must fail.
# "Wrong" means: no row says this about this question. The rule under test is not asked.
OUT="$(node --input-type=module -e '
import fs from "node:fs";
import { norm, problems } from "./scripts/check-guide.mjs";
const rows = JSON.parse(fs.readFileSync("web/src/exam/questions/office.json", "utf8"));
const end = Date.now() + 120_000;
const truth = new Map(rows.map((q) => [q.q, q.answers[0]]));
// Each row is read against its own proof lines only, as the page would give them.
const pages = rows.map((q) => Object.fromEntries([q, q.also].filter(Boolean).map((x) => [x.source, norm(x.proof.join("\n"))])));
const passes = (i, change, answer = rows[i].answers[0]) => {
  if (Date.now() > end) throw new Error("the swap test ran longer than 2 minutes");
  const q = { ...rows[i], ...change, answers: [answer, "distractor one", "distractor two", "distractor three"] };
  return !problems("office", [q], {}, pages[i], q.checked).length;
};
const count = (name, cases) => {
  const wrong = cases.filter(([i, change, answer]) => truth.get(change.q ?? rows[i].q) !== (answer ?? rows[i].answers[0]));
  const passed = wrong.filter(([i, change, answer]) => passes(i, change, answer));
  const shown = passed.slice(0, 3).map(([i, change, answer]) => `${rows[i].id} <- ${answer ?? change.q}`);
  console.log(`${name} passed: ${passed.length} of ${wrong.length}: ${shown.join("; ")}`);
};
console.log(`right rows passed: ${rows.filter((_, i) => passes(i, {})).length} of ${rows.length}`);
const pairs = rows.flatMap((_, i) => rows.map((_, j) => [i, j]).filter(([, j]) => j !== i));
count("office and place swaps", pairs.map(([i, j]) => [i, { id: rows[j].id, place: rows[j].place, q: rows[j].q }]));
count("question swaps", pairs.map(([i, j]) => [i, { q: rows[j].q }]));
const PLACES = ["the House of Commons", "the Northwest Territories", "Newfoundland and Labrador", "British Columbia",
  "Prince Edward Island", "New Brunswick", "Nova Scotia", "Saskatchewan", "Manitoba", "Alberta", "Ontario", "Quebec",
  "Nunavut", "Toronto", "Yukon", "Canada"];
const at = (q) => PLACES.find((p) => q.q.includes(p));
if (rows.some((q) => !at(q))) throw new Error("a question names no known place");
const others = pairs.filter(([i, j]) => at(rows[i]) !== at(rows[j]));
count("office swaps", others.map(([i, j]) => [i, { q: rows[j].q.replace(at(rows[j]), at(rows[i])) }]));
count("place swaps", others.map(([i, j]) => [i, { q: rows[i].q.replace(at(rows[i]), at(rows[j])) }]));
const party = (name) => /\b(party|bloc)\b/i.test(name);
count("holder swaps", pairs.map(([i, j]) => [i, {}, rows[j].answers[0]]));
const parties = [...new Set(rows.flatMap((q) => q.answers).filter(party))];
count("party swaps", rows.flatMap((_, i) => parties.map((p) => [i, {}, p])));
const persons = rows.map((q, i) => [i, q.answers[0].replace(/^King /, "").split(" ")[0]]).filter(([i]) => !party(rows[i].answers[0]));
const bad = persons.filter(([i, own]) => persons.some(([, first]) => first !== own && passes(i, {}, rows[i].answers[0].replace(own, first))));
console.log(`wrong first names: ${bad.length} of ${persons.length} rows pass`);
')"
echo "$OUT"
has "right rows passed: $(jq length web/src/exam/questions/office.json) of " "office and place swaps passed: 0 of " \
  "question swaps passed: 0 of " "office swaps passed: 0 of " "place swaps passed: 0 of " "holder swaps passed: 0 of " \
  "party swaps passed: 0 of " "wrong first names: 0 of "

# "Deputy Premier", "Vice-Premier" and "former Premier" are other offices. A name inside a longer
# name is another person.
OUT="$(node --input-type=module -e '
import { norm, problems } from "./scripts/check-guide.mjs";
const url = "https://www.alberta.ca/premier";
const q = { id: "holder", q: "Who is the Premier of Alberta?", place: "alberta", answers: ["Ada Someone", "b2", "c3", "d4"],
  why: "A synthetic question for the test.", level: 1, source: url, checked: "2028-03-01" };
const see = (name, words) => console.log(`${name}: ${problems("office", [{ ...q, proof: [words] }], {}, { [url]: norm(words) }, "2028-03-10").join(" + ") || "none"}`);
see("holder", "Ada Someone, Premier of Alberta");
see("deputy", "Ada Someone, Deputy Premier of Alberta");
see("vice", "Ada Someone, Vice-Premier of Alberta");
see("former", "Ada Someone, former Premier of Alberta");
see("longer-name", "Mary Ada Someone, Premier of Alberta");
')"
has "holder: none"
for name in deputy vice former; do
  grep -q "^$name: .*no proof names Ada Someone as Premier" <<<"$OUT" || fail "\"$name\" before the office passed"
done
grep -q "^longer-name: .*no proof names Ada Someone" <<<"$OUT" || fail "a name inside a longer name passed"

# The old proof line can stay on a page that says the holder has left.
OUT="$(node --input-type=module -e '
import { norm, problems } from "./scripts/check-guide.mjs";
const url = "https://www.alberta.ca/premier";
const q = { id: "holder", q: "Who is the Premier of Alberta?", place: "alberta", answers: ["Ada Someone", "b2", "c3", "d4"],
  why: "A synthetic question for the test.", level: 1, source: url, checked: "2028-03-01",
  proof: ["Ada Someone, Premier of Alberta"] };
const see = (name, more) => console.log(`${name}: ${problems("office", [q], {}, { [url]: norm(`${q.proof[0]}. ${more}`) }, "2028-03-10").join(" + ") || "none"}`);
const bad = {
  "former-before": "Former Premier Ada Someone lives in Calgary.",
  "former-honourable": "The former Premier, the Honourable Ada B. Someone.",
  "former-after": "Ada Someone, former Premier of Alberta.",
  "ex": "Ex-Premier Ada Someone.",
  "acting": "Bo Other is the Acting Premier of Alberta.",
  "acting-name": "Ada Someone, Acting Premier.",
  "acting-far": "More news. ".repeat(40) + "Bo Other is the Acting Premier of Alberta.",
  "acting-before": "More news. ".repeat(40) + "Acting Premier: Bo Other, while Ada Someone is away.",
  "acting-after": "Ada Someone is on leave. Bo Other is Acting Premier.",
  "range": "Ada Someone (2019 - 2027)",
  "range-dated": "Ada Someone, Premier from May 24, 2023 to December 1, 2027",
  "until": "Ada Someone served as Premier until December 1, 2027.",
  "left": "Ada Someone resigned on December 1, 2027.",
  "term": "The term of Ada Someone ended in 2027.",
};
const good = {
  "still-there": "Ada Someone, October 11, 2022 - Present",
  "mandate": "Ada Someone leads Cabinet. Mandate of the Government of Alberta 2023-2029",
  "nav": "Former Premiers. News.",
  "other-former": "Former Premier Bo Other wrote a book. " + "More news. ".repeat(30),
  "other-range": "Bo Other (2019 - 2022) " + "More news. ".repeat(30),
};
for (const [name, more] of Object.entries(bad)) see(`bad-${name}`, more);
for (const [name, more] of Object.entries(good)) see(`good-${name}`, more);
')"
for name in former-before former-honourable former-after ex acting acting-name acting-far acting-before acting-after range range-dated until left term; do
  grep -q "^bad-$name: office/holder: the page says Ada Someone may no longer hold the office" <<<"$OUT" || fail "$name passed"
done
for name in still-there mandate nav other-former other-range; do
  has "good-$name: none"
done

# A change of holder on the holder's own page only: every row with a second page fails. Two late
# lists are no second page.
OUT="$(node --input-type=module -e '
import fs from "node:fs";
import { norm, problems } from "./scripts/check-guide.mjs";
const rows = JSON.parse(fs.readFileSync("web/src/exam/questions/office.json", "utf8"));
const two = rows.filter((q) => q.also);
const missed = two.filter((q) => {
  // The second page is the holder s own page: it names somebody else now.
  const name = new RegExp(q.answers[0].split(" ").at(-1), "gi");
  const pages = { [q.source]: norm(q.proof.join("\n")), [q.also.source]: norm(q.also.proof.join("\n").replace(name, "Otherperson")) };
  return !problems("office", [q], {}, pages, q.checked).length;
});
console.log(`own-page changes missed: ${missed.length} of ${two.length}: ${missed.map((q) => q.id).join(" ")}`);
for (const id of ["premier-northwest-territories", "lieutenant-governor-newfoundland-and-labrador"])
  console.log(`second ${id}: ${two.some((q) => q.id === id)}`);
const q = rows.find((x) => x.id === "leader-opposition-nova-scotia");
const also = { source: "https://www.gg.ca/en/node/94", proof: q.proof };
const pages = { [q.source]: norm(q.proof.join("\n")), [also.source]: norm(q.proof.join("\n")) };
console.log(`two-lists: ${problems("office", [{ ...q, also }], {}, pages, q.checked).join(" + ") || "none"}`);
')"
has "own-page changes missed: 0 of " "second premier-northwest-territories: true" \
  "second lieutenant-governor-newfoundland-and-labrador: true" \
  "two-lists: office/leader-opposition-nova-scotia: needs a second source"

echo "ok US-04 bad quote"
