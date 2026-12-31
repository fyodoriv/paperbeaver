#!/usr/bin/env bash
# US-04 (error): the old proof line can stay on a page after the holder has left. Only one wording
# proves it, and is a problem. A listed possible sign close to the name makes the question NOT
# CHECKED. A wording that is not listed can pass.
set -euo pipefail
source "$(dirname "$0")/lib.sh"
cd "$ROOT"

# Each line is "<level> <name of the case> <HTML of the page, after the proof line and a filler>". The
# levels: left (a problem, exit 1), maybe (NOT CHECKED) and none. A name that starts with "lg-" is
# for a Lieutenant Governor, any other for a Premier. The page is read in 2028.
cat > "$E2E_TMP/cases" <<'CASES'
left former-before <p>Former Premier Ada Someone lives in Calgary.</p>
left former-honours <p>The former Premier the Honourable Ada Someone lives in Calgary.</p>
left former-place-before <p>Former Alberta Premier Ada Someone.</p>
left ex <p>Ex-Premier Ada Someone.</p>
maybe served-as <p>Ada Someone served as Premier from May 24, 2023 to December 1, 2027.</p>
maybe served-office-first <p>Premier Ada Someone served from 2023-05-24 to 2027-12-01.</p>
maybe served-until <p>Ada Someone served as Premier until December 1, 2027.</p>
maybe in-office <p>Premier Ada Someone, in office 24 May 2023 - 1 December 2027</p>
maybe held-office <p>Ada Someone held office as Premier until Dec. 1, 2027</p>
maybe term-ended <p>Ada Someone's term as Premier ended on December 1, 2027.</p>
maybe term-of <p>The term of Ada Someone as Premier expired December 1, 2027.</p>
maybe back-again <p>Ada Someone served as Premier from May 1, 2012 to May 1, 2015. Ada Someone returned in 2023.</p>
maybe back-list <ul><li>Ada Someone served as Premier from May 1, 2012 to May 1, 2015.</li><li>Ada Someone, Premier 2023 to present</li></ul>
maybe back-second-term <p>The first term of Ada Someone ended May 1, 2023. The second began that day.</p>
maybe back-semicolon <p>Ada Someone served as Premier from May 1, 2012 to May 1, 2015; again since June 1, 2023.</p>
maybe ex-after <p>Ada Someone, ex-Premier of Alberta.</p>
maybe ex-other-office <p>Ex-Finance Minister Ada Someone spoke.</p>
maybe ex-mla <p>Ada Someone is an ex-MLA.</p>
maybe ex-leader <p>Ex-leader Ada Someone</p>
maybe ex-surname <p>Ex-Premier Someone spoke.</p>
maybe former-surname-after <p>Former Premier Ada Someone Brown spoke.</p>
maybe former-junior <p>Former Premier Ada Someone Jr. spoke.</p>
maybe split-years <table><tr><td>Ada Someone</td><td>2020</td><td>2021</td></tr></table>
maybe split-months <table><tr><td>Ada Someone</td><td>May 2020</td><td>May 2021</td></tr></table>
maybe former-after <p>Ada Someone, former Premier of Alberta.</p>
maybe letters-former <p>Ada Someone, A.O.E., former Premier of Alberta.</p>
maybe range-dated <p>Ada Someone, Premier from May 24, 2023 to December 1, 2027</p>
maybe range-iso <p>Ada Someone, Premier 2023-05-24 - 2027-12-01</p>
maybe range-day-first <p>Ada Someone, Premier 24 May 2023 to 1 December 2027</p>
maybe range-office-first <p>Premier Ada Someone, May 24, 2023 - Dec. 1, 2027</p>
maybe served-no-office <p>Ada Someone served as a nurse from May 1, 2001 to May 1, 2005.</p>
maybe served-returned <p>Ada Someone served as Premier from May 1, 2012 to May 1, 2015, returned in 2023.</p>
maybe served-longer-name <p>Mary Ada Someone served as Premier until December 1, 2027.</p>
maybe served-future <p>Ada Someone served as Premier until December 1, 2028.</p>
maybe former-comma <p>The former Premier, the Honourable Ada B. Someone.</p>
maybe former-other-office <p>Ada Someone, former Deputy Premier, was sworn in as Premier.</p>
maybe former-19th <p>Former 19th Premier Ada Someone.</p>
maybe former-place <p>Ada Someone, former Premier of Ontario.</p>
maybe former-next-name <p>Ada Someone, former Premier Bo Other.</p>
maybe former-longer-name <p>Mary Ada Someone, former Premier of Alberta.</p>
maybe former-brackets <p>Ada Someone (former)</p>
maybe past <p>Past Premier Ada Someone</p>
maybe acting <p>Ada Someone served as Acting Premier of Alberta in 2021.</p>
maybe interim <p>Ada Someone, Interim Leader</p>
maybe outgoing <p>The outgoing Premier, Ada Someone, spoke.</p>
maybe until <p>Ada Someone was until recently a teacher.</p>
maybe retired <p>Ada Someone, retired nurse</p>
maybe retiring <p>Ada Someone is retiring.</p>
maybe resigned <p>Ada Someone resigned on December 1, 2027.</p>
maybe stepped-aside <p>Ada Someone stepped aside.</p>
maybe stepped-down <p>Ada Someone steps down in May.</p>
maybe no-longer <p>Ada Someone is no longer in cabinet.</p>
maybe leaves <p>Ada Someone leaves office in May.</p>
maybe term-year <p>The term of Ada Someone ended in 2027.</p>
maybe range-years <p>Ada Someone (2019 - 2027)</p>
maybe range-this-year <p>Ada Someone, Premier 2024-2028</p>
maybe range-months <p>Ada Someone, Oct. 2022 - Dec. 2027</p>
maybe br-in-entry <ul><li>Bo Other<br>Ada Someone, retired</li></ul>
maybe surname-office <p>Premier Someone resigned on December 1, 2027.</p>
maybe table-rows <table><tr><td>Former Premier</td></tr><tr><td>Ada Someone</td></tr></table>
maybe heading-below <h2>Ada Someone</h2><p>Resigned October 1, 2027.</p>
maybe within-80 <p>Ada Someone spoke about roads, rivers, farms, schools and parks. Then resigned</p>
maybe lg-replaced-by <p>Ada Someone was replaced by Bo Other.</p>
maybe lg-succeeded <p>Bo Other succeeded Ada Someone as Lieutenant Governor.</p>
maybe lg-replacing <p>Bo Other was sworn in as Lieutenant Governor, replacing Ada Someone.</p>
maybe lg-removed <p>Ada Someone was removed from office.</p>
maybe lg-stepped-back <p>Ada Someone stepped back.</p>
maybe lg-retirement <p>The retirement of Ada Someone took effect on October 1, 2027.</p>
maybe lg-ended-term <p>Ada Someone ended her term in October.</p>
maybe lg-expired <p>The term of Lieutenant Governor Ada Someone expired.</p>
maybe lg-late <p>The late Ada Someone</p>
maybe lg-died <p>Ada Someone died on October 1, 2027.</p>
maybe lg-surname <p>Lieutenant Governor Someone resigned on October 1, 2027.</p>
maybe lg-table-row <table><tr><td>Ada Someone</td><td>September 1, 2021</td><td>October 1, 2027</td></tr></table>
maybe lg-heading <h2>Ada Someone</h2><p>Resigned October 1, 2027.</p>
maybe lg-annual-report <p>Annual report of Lieutenant Governor Ada Someone, April 1, 2026 to March 31, 2027</p>
maybe lg-itinerary <p>Itinerary of Lieutenant Governor Ada Someone, October 5, 2027 to October 9, 2027.</p>
maybe lg-month <p>Lieutenant Governor Ada Someone: September 1, 2027 to September 30, 2027</p>
maybe lg-message <p>Message from the Lieutenant Governor Ada Someone - June 1, 2027 to June 7, 2027.</p>
maybe lg-patron <p>Ada Someone as Lieutenant Governor from January 1, 2027 until December 30, 2027; patron of the fair.</p>
maybe lg-possessive <p>Portrait of former Lieutenant Governor Ada Someone's father.</p>
none acting-far <p>The Acting Premier of Alberta signed the order during the trip.</p>
none beyond-80 <p>Ada Someone spoke about roads, rivers, farms, schools, parks, lakes, hills, towns and bridges. Then resigned</p>
none surname-alone <p>Someone resigned.</p>
none still-there <p>Ada Someone, October 11, 2022 - Present</p>
none mandate <p>Ada Someone leads Cabinet. Mandate of the Government of Alberta 2023-2029</p>
none range-ahead <p>Ada Someone, Premier from May 1, 2023 to December 1, 2028</p>
none nav <p>Former Premiers. News.</p>
none other-former <p>Former Premier Bo Other wrote a book.</p>
none ex-officio <p>Ada Someone is an ex-officio member.</p>
none latest <p>Ada Someone shared the latest weekend news.</p>
CASES
export CASES="$E2E_TMP/cases"
OUT="$(node --input-type=module -e '
import fs from "node:fs";
import { pageText, problems, SIGNS } from "./scripts/check-guide.mjs";
const url = "https://www.alberta.ca/premier";
const q = { id: "holder", q: "Who is the Premier of Alberta?", place: "alberta", answers: ["Ada Someone", "b2", "c3", "d4"],
  why: "A synthetic question for the test.", level: 1, source: url, checked: "2028-03-01",
  proof: ["Ada Someone, Premier of Alberta"] };
// Words between two entries, longer than the distance that is read around a name.
const filler = `<p>${"More news about the province. ".repeat(4)}</p>`;
const lg = { ...q, q: "Who is the Lieutenant Governor of Alberta?", proof: ["Ada Someone, Lieutenant Governor of Alberta"] };
// The page is read on 2028-03-10, so 2028 is "this year".
const level = (html, row = q, pages = { [url]: pageText(`<main><p>${row.proof[0]}</p>${filler}${html}${filler}</main>`) }) => {
  const doubts = {};
  const bad = problems("office", [row], {}, pages, "2028-03-10", doubts);
  if (bad.some((x) => !x.includes("no longer holds the office"))) return bad.join(" + ");
  return bad.length ? "left" : doubts.holder ? "maybe" : "none";
};
let n = 0;
for (const line of fs.readFileSync(process.env.CASES, "utf8").trim().split("\n")) {
  const [, want, name, html] = line.match(/^(\S+) (\S+) (.*)$/);
  const got = level(html, name.startsWith("lg-") ? lg : q);
  n++;
  if (got !== want) console.log(`wrong ${name}: ${got}, not ${want}`);
}
console.log(`${n} cases read`);
// One sample for each listed sign, and each sample fits one sign only. So a sign that is taken off
// the list, or that can never match, fails here, and so does a new sign with no sample.
const samples = ["resigned", "retired", "stepped down", "replaced", "succeeded", "removed", "ended", "expired",
  "died", "the late", "acting", "interim", "outgoing", "until", "no longer", "left office", "formerly", "ex-MLA"];
const fits = (sign, s) => new RegExp(`(?<!\\p{L})(?:${sign})(?!\\p{L})`, "iu").test(s);
for (const sign of SIGNS) if (samples.filter((s) => fits(sign, s)).length !== 1) console.log(`wrong sign with no sample: ${sign}`);
for (const sample of samples)
  for (const who of ["Ada Someone,", "Premier Someone,"]) {
    const got = level(`<p>${who} ${sample}.</p>`);
    if (got !== "maybe") console.log(`wrong sample ${who} ${sample}: ${got}, not maybe`);
  }
console.log(`${samples.length} signs read`);
// The second page of a question is read the same way.
const second = "https://manitobalg.ca/";
const two = { ...q, also: { source: second, proof: ["Premier of Alberta, Ada Someone"] } };
const good = pageText(`<main><p>${q.proof[0]}</p></main>`);
const also = (more) => level("", two, { [url]: good, [second]: pageText(`<main><p>Premier of Alberta, Ada Someone</p>${more}</main>`) });
console.log(`second page: ${also("")} ${also("<p>Former Premier Ada Someone</p>")} ${also("<p>Ada Someone resigned</p>")}`);
// The words that are quoted are website text: they are masked, in a problem and in a doubt.
for (const line of ["Ada Someone resigned at 203.0.113.7", "Ada Someone served as Premier from 2024-05-24 to 2027-12-01"]) {
  const doubts = {};
  const said = problems("office", [q], {}, { [url]: pageText(`<p>${q.proof[0]}</p><p>${line}</p>`) }, "2028-03-10", doubts);
  console.log(`quoted: ${said.join()} ${doubts.holder ?? ""}`);
}
')"
has "$(grep -c . "$CASES") cases read" "18 signs read" "second page: none left maybe"
lacks "wrong " "203.0.113.7" "2027-12-01"
has 'resigned at ###.#.###.#' 'served as Premier from ####-##-## to ####-##-##'
echo "ok US-04 left holder"
