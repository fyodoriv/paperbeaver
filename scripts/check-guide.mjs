#!/usr/bin/env node
// Checks every exam question: its shape, and that its quote is in the official guide,
// Discover Canada. Facts newer than the guide (office holders and "now" notes) need words that
// are on their own official page instead (docs/decisions/0004). No page text is in git: the guide
// is fetched once into .cache/guide, the other pages into .cache/official and again after 7 days.
//   node scripts/check-guide.mjs            all topics
//   node scripts/check-guide.mjs history    one topic
//   node scripts/check-guide.mjs --refresh  fetch every page again first
// Exit 0: every question passes. Exit 1: problems, listed. Exit 3: a page is unreachable, so not everything was checked.
import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = path.join(path.dirname(fileURLToPath(import.meta.url)), "..");
const DIR = path.join(ROOT, "web/src/exam/questions");
const CACHE = path.join(ROOT, ".cache/guide");
const OFFICIAL = path.join(ROOT, ".cache/official");
const BASE =
  "https://www.canada.ca/en/immigration-refugees-citizenship/corporate/publications-manuals/discover-canada/read-online";
/** The guide's pages; the first name in "rights-resonsibilities" is IRCC's own spelling. */
export const CHAPTERS = [
  "applying-citizenship", "oath-citizenship", "rights-resonsibilities-citizenship", "who-are-canadians",
  "canadas-history", "modern-canada", "how-canadians-govern-themselves", "federal-elections",
  "justice-system", "canadian-symbols", "canadas-economy", "canadas-regions", "study-questions",
];
/** The right answer must not be the one longest choice more often than this (chance is 0.25). */
const LONGEST_MAX = 0.35;
/** The only sites that may prove a fact newer than the guide. */
const HOSTS = [
  "canada.ca", "gg.ca", "pm.gc.ca", "ourcommons.ca", "international.gc.ca", "elections.ca",
  "ontario.ca", "ola.org", "lgontario.ca", "toronto.ca", "manitobacourts.mb.ca",
  "alberta.ca", "assembly.ab.ca", "lieutenantgovernor.ab.ca", "www2.gov.bc.ca", "ltgov.bc.ca", "gov.mb.ca",
  "manitobalg.ca", "gnb.ca", "gov.nl.ca", "govhouse.nl.ca", "assembly.nl.ca", "ntlegislativeassembly.ca",
  "premier.novascotia.ca", "lt.gov.ns.ca", "assembly.nu.ca", "assnat.qc.ca", "saskatchewan.ca", "ltgov.sk.ca",
  "legassembly.sk.ca", "commissionerofyukon.ca",
];
/** An office holder read longer ago than this must be looked up again. */
const OFFICE_DAYS = 90;
const PAGE_DAYS = 7;
const DAY_MS = 86_400_000;

export function pageText(html) {
  const main = html.match(/<main[\s\S]*?<\/main>/)?.[0] ?? html;
  return main
    .replace(/<(script|style)[\s\S]*?<\/\1>/g, "")
    .replace(/<\/(p|li|h\d|div|dt|dd|figcaption|tr)>/g, "\n")
    .replace(/<[^>]+>/g, " ")
    .replace(/&nbsp;|&#160;/g, " ").replace(/&amp;/g, "&").replace(/&quot;/g, '"')
    .replace(/&eacute;/g, "é").replace(/&mdash;/g, "—").replace(/&ndash;/g, "–").replace(/&rsquo;/g, "'")
    .replace(/&#(\d+);/g, (_, n) => String.fromCodePoint(Number(n)))
    .replace(/[ \t]+/g, " ").replace(/ ?\n\s*/g, "\n").trim();
}
/** Same words, whatever the quotes, dashes, spaces and case. */
export const norm = (s) =>
  s.toLowerCase().normalize("NFKC").replace(/[‘’`]/g, "'").replace(/[“”«»]/g, '"')
    .replace(/[‐-―]/g, "-").replace(/\s+/g, " ").replace(/ ([.,;:!?)])/g, "$1").replace(/\( /g, "(").trim();

async function guide(refresh) {
  fs.mkdirSync(CACHE, { recursive: true });
  const out = {};
  for (const c of CHAPTERS) {
    const f = path.join(CACHE, `${c}.txt`);
    if (refresh || !fs.existsSync(f)) {
      const r = await fetch(`${BASE}/${c}.html`, { signal: AbortSignal.timeout(40_000) });
      if (!r.ok) throw new Error(`${c}: HTTP ${r.status}`);
      fs.writeFileSync(f, pageText(await r.text()));
    }
    out[c] = norm(fs.readFileSync(f, "utf8"));
  }
  return out;
}

export function official(url) {
  try {
    const u = new URL(url);
    return u.protocol === "https:" && HOSTS.includes(u.hostname.replace(/^www\./, ""));
  } catch {
    return false;
  }
}

/** Every page that proves a fact newer than the guide: `{ url: text }`. */
async function officialPages(lists, refresh) {
  fs.mkdirSync(OFFICIAL, { recursive: true });
  const out = {};
  for (const url of new Set(lists.flat().flatMap((q) => [q.source, q.now?.source]).filter(official))) {
    const f = path.join(OFFICIAL, `${createHash("sha256").update(url).digest("hex").slice(0, 16)}.txt`);
    const fresh = fs.existsSync(f) && Date.now() - fs.statSync(f).mtimeMs < PAGE_DAYS * DAY_MS;
    if (refresh || !fresh) {
      const r = await fetch(url, { headers: { "user-agent": "paperbeaver" }, signal: AbortSignal.timeout(40_000) });
      if (!r.ok) throw new Error(`${url}: HTTP ${r.status}`);
      fs.writeFileSync(f, pageText(await r.text()));
    }
    out[url] = norm(fs.readFileSync(f, "utf8"));
  }
  return out;
}

/** Problems of a fact newer than the guide: `{ source, checked, proof }`. */
function proven(fact, pages, today, maxDays) {
  const out = [];
  if (!official(fact.source)) out.push(`needs a page on an official site, not ${fact.source}`);
  const age = (Date.parse(today) - Date.parse(fact.checked)) / DAY_MS;
  if (!/^\d{4}-\d\d-\d\d$/.test(fact.checked ?? "") || Number.isNaN(age)) out.push("needs a checked date");
  else if (age < -1) out.push(`the checked date ${fact.checked} is in the future`);
  else if (age > maxDays) out.push(`last checked on ${fact.checked}: look it up again`);
  if (!Array.isArray(fact.proof) || !fact.proof.length || fact.proof.some((p) => typeof p !== "string" || p.length < 12))
    out.push("needs proof: words of 12 or more characters from its page");
  else if (official(fact.source))
    for (const p of fact.proof)
      if (!(pages[fact.source] ?? "").includes(norm(p))) out.push(`"${p.slice(0, 70)}" is not on ${fact.source}`);
  return out;
}

/** `text`: guide chapters. `pages`: official pages. Both hold text that went through `norm`. */
export function problems(topic, list, text, pages = {}, today = new Date().toISOString().slice(0, 10)) {
  const out = [];
  const say = (q, m) => out.push(`${topic}/${q?.id ?? "?"}: ${m}`);
  for (const q of list) {
    if (!/^[a-z0-9]+(-[a-z0-9]+)*$/.test(q.id ?? "")) say(q, "id must be kebab-case");
    if (!q.q || q.q.length < 12) say(q, "question missing or too short");
    const a = q.answers ?? [];
    const tf = a.length === 2 && a.includes("True") && a.includes("False");
    if (!tf && a.length !== 4) say(q, "needs 4 answers (the right one first), or True and False");
    if (new Set(a.map(norm)).size !== a.length) say(q, "two answers are the same");
    if (tf && !/^true or false:/i.test(q.q)) say(q, 'a True/False question starts with "True or false:"');
    if (!q.why || q.why.length < 20 || q.why.length > 280) say(q, "why needs 20 to 280 characters");
    if (q.level !== 1 && q.level !== 2) say(q, "level is 1 (core) or 2 (detail)");
    if (topic === "office") {
      for (const m of proven(q, pages, today, OFFICE_DAYS)) say(q, m);
      const surname = a[0]?.split(" ").pop();
      if (surname && !norm((q.proof ?? []).join(" ")).includes(norm(surname))) say(q, `no proof names ${surname}`);
      continue;
    }
    if (!CHAPTERS.includes(q.chapter)) say(q, `unknown chapter ${q.chapter}`);
    else if (!q.quote || q.quote.length < 20) say(q, "quote needs 20 or more characters");
    else if (!text[q.chapter].includes(norm(q.quote))) say(q, `quote not in ${q.chapter}: "${q.quote.slice(0, 70)}"`);
    if (q.now) for (const m of proven(q.now, pages, today, Infinity)) say(q, `now: ${m}`);
  }
  const four = list.filter((q) => q.answers?.length === 4);
  const longest = four.filter((q) => q.answers.slice(1).every((x) => x.length < q.answers[0].length)).length;
  if (four.length >= 8 && longest / four.length > LONGEST_MAX)
    say(null, `the right answer is the longest in ${longest} of ${four.length} (max ${LONGEST_MAX * 100} %)`);
  return out;
}

/** Guide chapters with no question. The study questions are a list, not a chapter. */
export const uncovered = (lists) =>
  CHAPTERS.filter((c) => c !== "study-questions" && !lists.flat().some((q) => q.chapter === c));

async function main() {
  const args = process.argv.slice(2);
  const only = args.filter((a) => !a.startsWith("--"));
  const files = fs.readdirSync(DIR).filter((f) => f.endsWith(".json")).sort();
  const lists = files.map((f) => JSON.parse(fs.readFileSync(path.join(DIR, f), "utf8")));
  let text;
  let pages;
  try {
    text = await guide(args.includes("--refresh"));
    pages = await officialPages(lists, args.includes("--refresh"));
  } catch (e) {
    console.error(`check-guide: a page is unreachable (${e.message}). Nothing was checked.`);
    process.exit(3);
  }
  const seen = new Map();
  const bad = uncovered(lists).map((c) => `no question covers the chapter ${c}`);
  let n = 0;
  let quoted = 0;
  let onPage = 0;
  for (const [i, f] of files.entries()) {
    const topic = f.replace(".json", "");
    const list = lists[i];
    for (const q of list)
      for (const k of [`id ${q.id}`, `question ${norm(q.q ?? "")}`]) {
        if (seen.has(k)) bad.push(`${topic}/${q.id}: same ${k.split(" ")[0]} as in ${seen.get(k)}`);
        seen.set(k, topic);
      }
    if (only.length && !only.includes(topic)) continue;
    const p = problems(topic, list, text, pages);
    bad.push(...p);
    n += list.length;
    const clean = list.filter((q) => !p.some((x) => x.startsWith(`${topic}/${q.id}: `))).length;
    if (topic === "office") onPage += clean;
    else quoted += clean;
    console.log(`${topic}: ${list.length} questions${p.length ? `, ${p.length} problem(s)` : ""}`);
  }
  if (!n) bad.push(`no topic named ${only.join(", ")}: nothing was checked`);
  for (const b of bad) console.log(`✗ ${b}`);
  console.log(
    `${quoted + onPage} of ${n} questions have their quote found: ${quoted} in the guide, ` +
      `${onPage} on an official page. ${bad.length} problem(s)`,
  );
  process.exit(bad.length ? 1 : 0);
}
if (process.argv[1] && fs.realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) await main();
