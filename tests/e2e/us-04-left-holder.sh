#!/usr/bin/env bash
# US-04 (error): the old proof line can stay on a page after the holder has left. A page that says so
# with no other reading is a problem. Any other such sign close to the name makes the question NOT
# CHECKED. Words far from the name, or in another entry of the page, do neither.
set -euo pipefail
source "$(dirname "$0")/lib.sh"
cd "$ROOT"

# Each line is "<level> <name of the case> <HTML of the page, after the proof line>". The levels:
# left (a problem, exit 1), maybe (NOT CHECKED) and none. "read <date>" sets the day it is read.
cat > "$E2E_TMP/cases" <<'CASES'
left former-before <p>Former Premier Ada Someone lives in Calgary.</p>
left former-after <p>Ada Someone, former Premier of Alberta.</p>
left ex <p>Ex-Premier Ada Someone.</p>
left letters-former <p>Ada Someone, A.O.E., former Premier of Alberta.</p>
left range-dated <p>Ada Someone, Premier from May 24, 2023 to December 1, 2027</p>
left range-iso <p>Ada Someone, Premier 2023-05-24 - 2027-12-01</p>
left range-day-first <p>Ada Someone, Premier 24 May 2023 to 1 December 2027</p>
left range-office-first <p>Premier Ada Someone, May 24, 2023 - Dec. 1, 2027</p>
maybe former-comma <p>The former Premier, the Honourable Ada B. Someone.</p>
maybe former-other-office <p>Ada Someone, former Deputy Premier, was sworn in as Premier.</p>
maybe former-speaker <p>Ada Someone, former Deputy Speaker, was elected Speaker.</p>
maybe former-19th <p>Former 19th Premier Ada Someone.</p>
maybe former-place <p>Ada Someone, former Premier of Ontario.</p>
maybe former-list <p>Bo Other, former Premier, Ada Someone, Premier.</p>
maybe former-next-name <p>Ada Someone, former Premier Bo Other.</p>
maybe former-longer-name <p>Mary Ada Someone, former Premier of Alberta.</p>
maybe former-brackets <p>Ada Someone (former)</p>
maybe past <p>Past Premier Ada Someone</p>
maybe past-acting <p>Ada Someone served as Acting Premier of Alberta in 2021.</p>
maybe replaced-acting <p>Ada Someone replaced the Acting Speaker.</p>
maybe acting-name <p>Ada Someone, Acting Premier.</p>
maybe acting-after <p>Ada Someone is on leave. Bo Other is Acting Premier.</p>
maybe interim <p>Ada Someone, Interim Leader</p>
maybe until-teacher <p>Ada Someone was until recently a teacher.</p>
maybe until-now <p>Ada Someone served as Premier until now.</p>
maybe until-date <p>Ada Someone served as Premier until December 1, 2027.</p>
maybe until-before <p>Premier until 2027: Ada Someone</p>
maybe letters-until <p>Ada Someone, O.C., until 2027</p>
maybe retired <p>Ada Someone, retired nurse</p>
maybe resigned <p>Ada Someone resigned on December 1, 2027.</p>
maybe since-resigned <p>Ada Someone has since resigned.</p>
maybe resignation <p>Ada Someone announced their resignation.</p>
maybe stepped-aside <p>Ada Someone stepped aside.</p>
maybe no-longer <p>Ada Someone is no longer in cabinet.</p>
maybe leaves <p>Ada Someone leaves office in May.</p>
maybe succeeded <p>Ada Someone was succeeded by Bo Other.</p>
maybe term <p>The term of Ada Someone ended in 2027.</p>
maybe term-as <p>Ada Someone's term as Premier ended.</p>
maybe range-years <p>Ada Someone (2019 - 2027)</p>
maybe letters-range <p>Ada Someone, A.O.E. (2019 - 2027)</p>
maybe range-no-office <p>Ada Someone (May 24, 2019 - December 1, 2027)</p>
maybe range-this-year <p>Ada Someone, Premier 2024-2028</p>
maybe range-months <p>Ada Someone, Oct. 2022 - Dec. 2027</p>
maybe range-earlier-role <p>Ada Someone served from 2012 to 2015.</p>
maybe range-returned <p>Ada Someone, Premier from 2012 to 2015, returned in 2023.</p>
maybe range-full-returned <p>Ada Someone, Premier from May 1, 2012 to May 1, 2015, returned in 2023.</p>
maybe br-in-entry <ul><li>Bo Other<br>Ada Someone, retired</li></ul>
none acting-far <p>The Acting Premier of Alberta signed the order during the trip.</p>
none menu <ul><li><a href="/a">Former Premier</a></li><li><a href="/b">Ada Someone</a></li></ul>
none menu-links <nav><a href="/a">Former Premier</a> <a href="/b">Ada Someone</a></nav>
none table-rows <table><tr><td>Former Premier</td></tr><tr><td>Ada Someone</td></tr></table>
none table-cells <table><tr><td>Former Premier</td><td>Ada Someone</td></tr></table>
none line-break <p>Former Premier<br>Ada Someone</p>
none headings <h2>Former Premier</h2><h2>Ada Someone</h2>
none still-there <p>Ada Someone, October 11, 2022 - Present</p>
none mandate <p>Ada Someone leads Cabinet. Mandate of the Government of Alberta 2023-2029</p>
none range-ahead <p>Ada Someone, Premier from May 1, 2023 to December 1, 2028</p>
none nav <p>Former Premiers. News.</p>
none other-former <p>Former Premier Bo Other wrote a book. More news. More news. More news. More news. More news. More news. More news. More news. More news.</p>
none ex-officio <p>Ada Someone is an ex-officio member.</p>
CASES
export CASES="$E2E_TMP/cases"
OUT="$(node --input-type=module -e '
import fs from "node:fs";
import { pageText, problems } from "./scripts/check-guide.mjs";
const url = "https://www.alberta.ca/premier";
const q = { id: "holder", q: "Who is the Premier of Alberta?", place: "alberta", answers: ["Ada Someone", "b2", "c3", "d4"],
  why: "A synthetic question for the test.", level: 1, source: url, checked: "2028-03-01",
  proof: ["Ada Someone, Premier of Alberta"] };
// The page is read on 2028-03-10, so 2028 is "this year".
const level = (html, row = q, pages = { [url]: pageText(`<main><p>${row.proof[0]}</p>${html}</main>`) }) => {
  const doubts = {};
  const bad = problems("office", [row], {}, pages, "2028-03-10", doubts);
  if (bad.some((x) => !x.includes("no longer holds the office"))) return bad.join(" + ");
  return bad.length ? "left" : doubts.holder ? "maybe" : "none";
};
let n = 0;
for (const line of fs.readFileSync(process.env.CASES, "utf8").trim().split("\n")) {
  const [, want, name, html] = line.match(/^(\S+) (\S+) (.*)$/);
  const got = level(html);
  n++;
  if (got !== want) console.log(`wrong ${name}: ${got}, not ${want}`);
}
console.log(`${n} cases read`);
// The second page of a question is read the same way.
const second = "https://manitobalg.ca/";
const two = { ...q, also: { source: second, proof: ["Premier of Alberta, Ada Someone"] } };
const good = pageText(`<main><p>${q.proof[0]}</p></main>`);
const also = (more) => level("", two, { [url]: good, [second]: pageText(`<main><p>Premier of Alberta, Ada Someone</p>${more}</main>`) });
console.log(`second page: ${also("")} ${also("<p>Former Premier Ada Someone</p>")} ${also("<p>Ada Someone resigned</p>")}`);
// The words that are quoted are website text: they are masked, in a problem and in a doubt.
for (const line of ["Ada Someone resigned at 203.0.113.7", "Ada Someone, 198 Main, Premier 2024-05-24 - 2027-12-01"]) {
  const doubts = {};
  const said = problems("office", [q], {}, { [url]: pageText(`<p>${q.proof[0]}</p><p>${line}</p>`) }, "2028-03-10", doubts);
  console.log(`quoted: ${said.join()} ${doubts.holder ?? ""}`);
}
')"
has "$(grep -c . "$CASES") cases read" "second page: none left maybe"
lacks "wrong " "203.0.113.7" "198 Main" "2027-12-01"
has 'resigned at ###.#.###.#' '### Main, Premier ####-##-## - ####-##-##'
echo "ok US-04 left holder"
