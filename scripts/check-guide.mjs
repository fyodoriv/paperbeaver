#!/usr/bin/env node
// Checks every exam question: its shape, and that its quote is in the official guide,
// Discover Canada. Facts newer than the guide (office holders and "now" notes) need words that
// are on their own official page instead (docs/decisions/0004). No page text is in git: the guide
// is fetched once into .cache/guide, the other pages into .cache/official and again after 7 days.
//   node scripts/check-guide.mjs            all topics
//   node scripts/check-guide.mjs history    one topic
//   node scripts/check-guide.mjs --refresh  fetch every page again first
// Exit 0: no problem found. Exit 1: problems, listed (a missing page, HTTP 404 or 410, is one).
// A page that refuses (403, 429, 5xx) or does not answer is tried 3 times, then listed as NOT CHECKED,
// and its site is not asked again in this run. That is a warning. It fails with exit 3 when a question
// there is new or changed against the base, when more than 20 questions were not checked, when no
// site answered (saved pages can leave one site to ask, so up to 3 others are asked first), and in
// the weekly run.
import { execFileSync } from "node:child_process";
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
  "alberta.ca", "assembly.ab.ca", "www2.gov.bc.ca", "ltgov.bc.ca", "gov.mb.ca",
  "gnb.ca", "gov.nl.ca", "assembly.nl.ca",
  "premier.novascotia.ca", "lt.gov.ns.ca", "assembly.nu.ca", "assnat.qc.ca", "saskatchewan.ca",
  "legassembly.sk.ca", "commissionerofyukon.ca",
];
/** An office holder read longer ago than this must be looked up again. */
const OFFICE_DAYS = 90;
const PAGE_DAYS = 7;
const DAY_MS = 86_400_000;
/** More questions than this that were not checked is a failure, in every run. */
const MAX_UNREAD = 20;
const TRIES = 3;
/** The wait before the second try; twice this before the third. Tests set 0. */
const WAIT_MS = Number(process.env.CHECK_GUIDE_WAIT_MS ?? 5000);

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

/** Sites that did not answer in this run: they are not asked again. */
const silent = new Set();
/** Whether any request was made, and whether any got an answer: none at all means no network. */
const net = { asked: false, answered: false };
/** A page that answered must have words that can be read. */
function read(html) {
  try {
    const text = pageText(html);
    return text ? { text } : { dead: "an empty page" };
  } catch (e) {
    return { dead: `cannot be read: ${e.message}` };
  }
}
/**
 * No site answered so far. With saved pages, a run may ask only one site, and that site can be the
 * silent one. So up to 3 other sites are asked: any answer, also a refusal, means the network is up.
 */
async function askOthers(urls) {
  const others = new Map(urls.map((u) => [new URL(u).host, u]).filter(([host]) => !silent.has(host)));
  for (const url of [...others.values()].slice(0, 3)) {
    try {
      await fetch(url, { method: "HEAD", signal: AbortSignal.timeout(10_000) });
      net.answered = true;
      return;
    } catch {
      // Silent too: ask the next one.
    }
  }
}
/** The page's text, or `dead` (the page is gone or wrong) or `down` (the site refuses or is silent). */
async function download(url, headers) {
  const { host } = new URL(url);
  if (silent.has(host)) return { down: `not asked again: ${host} did not answer` };
  let why;
  for (let i = 0; i < TRIES; i++) {
    if (i) await new Promise((r) => setTimeout(r, i * WAIT_MS));
    try {
      net.asked = true;
      const r = await fetch(url, { headers, signal: AbortSignal.timeout(40_000) });
      net.answered = true;
      if (r.ok) return read(await r.text());
      why = `HTTP ${r.status}`;
      if (![403, 429].includes(r.status) && r.status < 500) return { dead: why };
    } catch (e) {
      why = e.cause?.code ?? e.message;
    }
  }
  silent.add(host);
  return { down: why };
}

const saved = (file) => norm(fs.readFileSync(file, "utf8"));

/**
 * The saved copy, else a new one. A saved copy that lacks some of the `words` is asked again: a
 * login page saved on a bad network must not fail later runs. When that site refuses or is silent,
 * the saved copy stays, and so does its problem.
 * `null` when the page was not read: `lost` then says why.
 */
async function page(url, file, again, headers, lost, words) {
  const stale = !again && words.some((w) => !saved(file).includes(norm(w)));
  if (again || stale) {
    const got = await download(url, headers);
    if (got.text === undefined) {
      if (stale && got.down) return saved(file);
      lost.push({ url, ...got });
      // Printed at once: a run that is cut off still shows why.
      if (got.down) {
        const line = `NOT CHECKED: ${url} (${got.down})`;
        console.log(line);
        if (process.env.GITHUB_ACTIONS) console.log(`::warning title=check-guide::${line}`);
      }
      return null;
    }
    fs.writeFileSync(file, got.text);
  }
  return saved(file);
}

const strings = (words) => words.flat().filter((w) => typeof w === "string");
const chapterUrl = (c) => `${BASE}/${c}.html`;
async function guide(lists, refresh, lost) {
  fs.mkdirSync(CACHE, { recursive: true });
  const out = {};
  for (const c of CHAPTERS) {
    const f = path.join(CACHE, `${c}.txt`);
    const words = strings(lists.flat().filter((q) => q.chapter === c).map((q) => q.quote));
    out[c] = await page(chapterUrl(c), f, refresh || !fs.existsSync(f), {}, lost, words);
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
async function officialPages(lists, refresh, lost) {
  fs.mkdirSync(OFFICIAL, { recursive: true });
  const out = {};
  for (const url of new Set(lists.flat().flatMap((q) => [q.source, q.now?.source]).filter(official))) {
    const f = path.join(OFFICIAL, `${createHash("sha256").update(url).digest("hex").slice(0, 16)}.txt`);
    const fresh = fs.existsSync(f) && Date.now() - fs.statSync(f).mtimeMs < PAGE_DAYS * DAY_MS;
    const words = strings(lists.flat().flatMap((q) => [q, q.now].filter((x) => x?.source === url).map((x) => x.proof ?? [])));
    out[url] = await page(url, f, refresh || !fresh, { "user-agent": "paperbeaver" }, lost, words);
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
  else if (official(fact.source) && pages[fact.source] !== null)
    for (const p of fact.proof)
      if (!(pages[fact.source] ?? "").includes(norm(p))) out.push(`"${p.slice(0, 70)}" is not on ${fact.source}`);
  return out;
}

/** `text`: guide chapters. `pages`: official pages. Both hold text that went through `norm`; `null`: not read. */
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
    else if (text[q.chapter] !== null && !text[q.chapter].includes(norm(q.quote))) say(q, `quote not in ${q.chapter}: "${q.quote.slice(0, 70)}"`);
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

/** What a page must show for a question: a change here needs a look at the page. */
const claim = (q) => JSON.stringify([q.quote, q.proof, q.source, q.chapter, q.checked, q.now]);
/**
 * The claims at the base: the pull request's base or the commit before the push in CI, else
 * origin/main. `null` when the base cannot be read.
 */
function baseClaims() {
  try {
    const file = process.env.GITHUB_EVENT_PATH;
    const event = file ? JSON.parse(fs.readFileSync(file, "utf8")) : {};
    const ref = event.pull_request?.base?.sha ?? event.before ?? "origin/main";
    const git = (...a) => execFileSync("git", ["-C", ROOT, ...a], { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] });
    const files = git("ls-tree", "--name-only", ref, "--", "web/src/exam/questions/").split("\n");
    const all = files.filter((f) => f.endsWith(".json")).flatMap((f) => JSON.parse(git("show", `${ref}:${f}`)));
    return new Map(all.map((q) => [q.id, claim(q)]));
  } catch {
    return null;
  }
}

/** Why the run cannot pass although nothing is known to be wrong. `unread`: `{ name, q, url }`. */
function held(unread, down) {
  const out = [];
  if (unread.length) {
    const before = baseClaims();
    if (!before) out.push("cannot read the base, so a new or changed question could be among those not checked");
    else
      for (const { name, q, url } of unread)
        if (before.get(q.id) !== claim(q)) out.push(`${name} is new or changed, and its page was not read: ${url}`);
  }
  if (unread.length > MAX_UNREAD)
    out.push(`${unread.length} questions were not checked, more than the limit of ${MAX_UNREAD}`);
  if (net.asked && !net.answered) out.push("no site answered: is the network up?");
  // The weekly run has no one waiting on it: there, a page that was not read is a failure.
  if (down.size && process.env.GITHUB_EVENT_NAME === "schedule") out.push("the weekly run needs every page");
  return out;
}

async function main() {
  const args = process.argv.slice(2);
  const only = args.filter((a) => !a.startsWith("--"));
  const files = fs.readdirSync(DIR).filter((f) => f.endsWith(".json")).sort();
  const lists = files.map((f) => JSON.parse(fs.readFileSync(path.join(DIR, f), "utf8")));
  const lost = [];
  const text = await guide(lists, args.includes("--refresh"), lost);
  const pages = await officialPages(lists, args.includes("--refresh"), lost);
  const down = new Set(lost.filter((x) => x.down).map((x) => x.url));
  const dead = new Set(lost.filter((x) => x.dead).map((x) => x.url));
  if (![...Object.values(text), ...Object.values(pages)].some((t) => t !== null) && down.size) {
    console.error("check-guide: no page could be read. Nothing was checked.");
    process.exit(3);
  }
  const urls = (q) => [q.chapter && chapterUrl(q.chapter), q.source, q.now?.source];
  const unread = [];
  const seen = new Map();
  const bad = uncovered(lists).map((c) => `no question covers the chapter ${c}`);
  bad.push(...lost.filter((x) => x.dead).map((x) => `${x.url}: ${x.dead}`));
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
    for (const q of list) {
      const url = urls(q).find((u) => down.has(u));
      if (url) unread.push({ name: `${topic}/${q.id}`, q, url });
    }
    const clean = list.filter((q) => !urls(q).some((u) => down.has(u) || dead.has(u)) && !p.some((x) => x.startsWith(`${topic}/${q.id}: `))).length;
    if (topic === "office") onPage += clean;
    else quoted += clean;
    console.log(`${topic}: ${list.length} questions${p.length ? `, ${p.length} problem(s)` : ""}`);
  }
  if (!n) bad.push(`no topic named ${only.join(", ")}: nothing was checked`);
  for (const b of bad) console.log(`✗ ${b}`);
  if (net.asked && !net.answered) await askOthers([chapterUrl(CHAPTERS[0]), ...Object.keys(pages)]);
  const stop = held(unread, down);
  for (const h of stop) console.log(`STOP: ${h}`);
  console.log(
    `${quoted + onPage} of ${n} questions have their quote found: ${quoted} in the guide, ` +
      `${onPage} on an official page${unread.length ? `, ${unread.length} not checked` : ""}. ${bad.length} problem(s)`,
  );
  process.exit(bad.length ? 1 : stop.length ? 3 : 0);
}
if (process.argv[1] && fs.realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) await main();
