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
const q = { id: "holder", q: "Who is the synthetic office holder?", answers: ["Nobody", "b2", "c3", "d4"],
  why: "A synthetic question for the test.", level: 1 };
const url = "https://www.gg.ca/en/governor-general";
const see = (name, x, pages) => console.log(name, problems("office", [{ ...q, ...x }], {}, pages, "2028-03-10").join(" + ") || "none");
see("made-up:", { source: "https://example.com", checked: "1999-01-01" });
see("not-there:", { source: url, checked: "2028-03-01", proof: ["Nobody, Governor General"] }, { [url]: "someone else" });
see("good:", { source: url, checked: "2028-03-01", proof: ["Nobody, Governor General"] }, { [url]: "nobody, governor general of canada" });
see("wrong-name:", { answers: ["Ada Someone", "b2", "c3", "d4"], source: url, checked: "2028-03-01", proof: ["Nobody, Governor General"] }, { [url]: "nobody, governor general of canada" });
const long = Array.from({ length: 8 }, (_, i) => ({ ...q, id: `long-${i}`, answers: ["the longest answer", "b", "c", "d"] }));
console.log(problems("history", long, {}).filter((x) => x.includes("longest")).join());
console.log("uncovered:", uncovered([[{ chapter: "canadas-history" }]]).length);
')"
has "official site, not https://example.com" "last checked on 1999-01-01" "needs proof" \
  'not-there: office/holder: "Nobody, Governor General" is not on' "good: none" \
  "wrong-name: office/holder: no proof names Someone" \
  "the right answer is the longest in 8 of 8" "uncovered: 11"

# The Governor General's list can be months late: a question that uses it needs a second page too.
OUT="$(node --input-type=module -e '
import { problems } from "./scripts/check-guide.mjs";
const list = "https://www.gg.ca/en/node/94";
const second = "https://manitobalg.ca/";
const q = { id: "holder", q: "Who is the synthetic office holder?", answers: ["Nobody", "b2", "c3", "d4"],
  why: "A synthetic question for the test.", level: 1, source: list, checked: "2028-03-01", proof: ["Nobody, Governor of it"] };
const also = { source: second, proof: ["Governor of it, Nobody"] };
const pages = { [list]: "nobody, governor of it", [second]: "governor of it, nobody" };
const see = (name, x, p = pages) => console.log(name, problems("office", [{ ...q, ...x }], {}, p, "2028-03-10").join(" + ") || "none");
see("one-source:", {});
see("same-page:", { also: { source: list, proof: q.proof } });
see("moved-on:", { also }, { ...pages, [second]: "governor of it, someone else" });
see("two-sources:", { also });
see("listed:", { id: "lieutenant-governor-quebec" });
')"
has "one-source: office/holder: needs a second source" "same-page: office/holder: needs a second source" \
  'moved-on: office/holder: also: "Governor of it, Nobody" is not on' "two-sources: none" "listed: none"

# Every real office question: each wrong holder or party put in the right place must fail.
OUT="$(node --input-type=module -e '
import fs from "node:fs";
import { norm, problems } from "./scripts/check-guide.mjs";
const list = JSON.parse(fs.readFileSync("web/src/exam/questions/office.json", "utf8"));
const passed = [];
let swaps = 0;
for (const q of list) {
  const pages = Object.fromEntries([q, q.also].filter(Boolean).map((x) => [x.source, norm(x.proof.join("\n"))]));
  for (let i = 1; i < q.answers.length; i++) {
    const answers = [...q.answers];
    [answers[0], answers[i]] = [answers[i], answers[0]];
    swaps++;
    if (!problems("office", [{ ...q, answers }], {}, pages, q.checked).length) passed.push(`${q.id}=${answers[0]}`);
  }
}
console.log(`swaps passed: ${passed.length} of ${swaps}: ${passed.join(", ")}`);
')"
has "swaps passed: 0 of "

echo "ok US-04 bad quote"
