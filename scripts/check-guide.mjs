#!/usr/bin/env node
// Checks every exam question: its shape, and that its quote is in the official guide,
// Discover Canada. The guide text is not in git: it is fetched once into .cache/guide.
//   node scripts/check-guide.mjs            all topics
//   node scripts/check-guide.mjs history    one topic
//   node scripts/check-guide.mjs --refresh  fetch the guide again first
// Exit 0: every question passes. Exit 1: problems, listed. Exit 3: the guide is unreachable.
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = path.join(path.dirname(fileURLToPath(import.meta.url)), "..");
const DIR = path.join(ROOT, "web/src/exam/questions");
const CACHE = path.join(ROOT, ".cache/guide");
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

export function problems(topic, list, text) {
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
      if (!/^https:\/\//.test(q.source ?? "")) say(q, "office questions need an official source URL");
      if (!/^\d{4}-\d\d-\d\d$/.test(q.checked ?? "")) say(q, "office questions need a checked date");
      continue;
    }
    if (!CHAPTERS.includes(q.chapter)) say(q, `unknown chapter ${q.chapter}`);
    else if (!q.quote || q.quote.length < 20) say(q, "quote needs 20 or more characters");
    else if (!text[q.chapter].includes(norm(q.quote))) say(q, `quote not in ${q.chapter}: "${q.quote.slice(0, 70)}"`);
    if (q.now && !/^https:\/\//.test(q.now.source ?? "")) say(q, "now needs an official source URL");
  }
  const four = list.filter((q) => q.answers?.length === 4);
  const longest = four.filter((q) => q.answers.slice(1).every((x) => x.length < q.answers[0].length)).length;
  if (four.length >= 8 && longest / four.length > LONGEST_MAX)
    say(null, `the right answer is the longest in ${longest} of ${four.length} (max ${LONGEST_MAX * 100} %)`);
  return out;
}

async function main() {
  const args = process.argv.slice(2);
  const only = args.filter((a) => !a.startsWith("--"));
  let text;
  try {
    text = await guide(args.includes("--refresh"));
  } catch (e) {
    console.error(`check-guide: canada.ca is unreachable (${e.message}). Nothing was checked.`);
    process.exit(3);
  }
  const files = fs.readdirSync(DIR).filter((f) => f.endsWith(".json")).sort();
  const seen = new Map();
  const bad = [];
  let n = 0;
  let quoted = 0;
  for (const f of files) {
    const topic = f.replace(".json", "");
    const list = JSON.parse(fs.readFileSync(path.join(DIR, f), "utf8"));
    for (const q of list)
      for (const k of [`id ${q.id}`, `question ${norm(q.q ?? "")}`]) {
        if (seen.has(k)) bad.push(`${topic}/${q.id}: same ${k.split(" ")[0]} as in ${seen.get(k)}`);
        seen.set(k, topic);
      }
    if (only.length && !only.includes(topic)) continue;
    const p = problems(topic, list, text);
    bad.push(...p);
    n += list.length;
    quoted += list.filter((q) => topic !== "office" && !p.some((x) => x.startsWith(`${topic}/${q.id}: quote`))).length;
    console.log(`${topic}: ${list.length} questions${p.length ? `, ${p.length} problem(s)` : ""}`);
  }
  if (!n) bad.push(`no topic named ${only.join(", ")}: nothing was checked`);
  for (const b of bad) console.log(`✗ ${b}`);
  console.log(`${n} questions, ${quoted} with a quote found in the guide, ${bad.length} problem(s)`);
  process.exit(bad.length ? 1 : 0);
}
if (process.argv[1] === fileURLToPath(import.meta.url)) await main();
