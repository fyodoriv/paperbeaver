#!/usr/bin/env node
// Checks every exam question: its shape, and that its quote is in the official guide,
// Discover Canada. Facts newer than the guide (office holders and "now" notes) need words that
// are on their own official page instead (docs/decisions/0004). For an office holder those words
// must name the holder in full, the office and the place. A legislature's own site counts as its
// place. No page text is in git: the guide is fetched once into .cache/guide, the other pages into
// .cache/official and again after 7 days.
//   node scripts/check-guide.mjs            all topics
//   node scripts/check-guide.mjs history    one topic
//   node scripts/check-guide.mjs --refresh  fetch every page again first
// Exit 0: no problem found. Exit 1: problems, listed (a missing page, HTTP 404 or 410, is one).
// A page that answers without a fact is asked 2 more times (60 seconds a run at most, in all).
// A page that refuses (403, 429, 5xx) or does not answer is tried 3 times, then listed as NOT CHECKED,
// and its site is not asked again in this run. So is a robot's waiting page (HTTP 200, a known whole
// title, without the fact). That is a warning. It fails with exit 3 when a question there is new or
// changed against the base, when more than 20 questions were not checked, when no
// site answered (saved pages can leave one site to ask, so up to 3 others are asked first), and in
// the weekly run. It stops with exit 3 after 8 minutes: then nothing counts as checked.
// An office question whose only page is a list that can be months late is NOT CHECKED too.
// An office page can keep the old proof line after the holder has left. Two wordings prove that the
// holder left, and are a problem (see saysLeft). A listed possible sign close to the name makes the
// question NOT CHECKED (see SIGNS). The check knows these wordings only: another one can pass.
// On a push to main, CI sets CHECK_PROVEN to the last commit of the merged pull request when its
// gate passed (scripts/proven-head.sh). A refused row with the same claim there does not stop the run.
// It still counts in the limit of 20.
import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { askOthers, bare, base, download, errorText, mask, net, notChecked, weekly } from "./download.mjs";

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
  "lieutenantgovernor.ab.ca", "manitobalg.ca", "ltgov.sk.ca", "commissioner.gov.nt.ca",
  "gnwt.ca", "govhouse.nl.ca",
];
/**
 * These lists can be months late, and a page that nobody updated still passes. So a question that
 * uses one names a second page in `also`. With no second page it is NOT CHECKED.
 */
const LATE_LISTS = {
  "https://www.gg.ca/en/node/94": "the Governor General's list",
  "https://www.legassembly.sk.ca/library/research-help/premiers-of-canada-and-leaders-of-opposition/":
    "the Saskatchewan legislative library's list",
};
/** An office holder read longer ago than this must be looked up again. */
const OFFICE_DAYS = 90;
const PAGE_DAYS = 7;
const DAY_MS = 86_400_000;
/** More questions than this that were not checked is a failure, in every run. */
const MAX_UNREAD = 20;
/** With every site silent a run would take over 20 minutes. Tests set less. */
const LIMIT_MS = Number(process.env.CHECK_GUIDE_LIMIT_MS ?? 8 * 60_000);
const BLOCK = new RegExp(
  "</?(?:p|li|h\\d|div|dt|dd|dl|figcaption|figure|tr|td|th|table|caption|ul|ol|nav|section|article|header|" +
    "footer|aside|blockquote|br|hr|option|button|address|form)(?![\\w-])[^>]*>",
  "gi",
);
export function pageText(html) {
  const main = html.match(/<main[\s\S]*?<\/main>/)?.[0] ?? html;
  // One line for each block, list entry, table cell and link in a row of links: words from two of
  // them are never read as one sentence. A line break in the HTML source is only a space.
  return main
    .replace(/<(script|style)[\s\S]*?<\/\1>/g, "")
    .replace(/\s+/g, " ")
    .replace(/<\/a>\s*(?=<a[\s>])/gi, "\n")
    .replace(BLOCK, "\n")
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

/** A page that answered must have words that can be read. */
function read(html) {
  try {
    const text = pageText(html);
    return text ? { text } : { dead: "an empty page" };
  } catch (e) {
    return { dead: `cannot be read: ${mask(e.message)}` };
  }
}
/** A saved page, with its lines. */
const saved = (file) => fs.readFileSync(file, "utf8");

/** Waits until the pipes took all the text: on macOS process.exit() drops what a full one still holds. */
const flushed = () =>
  Promise.all([process.stdout, process.stderr].map((s) => new Promise((r) => s.once("error", r).write("", r))));
/** How long the time-limit stop waits for a reader, before it ends the run anyway. */
const FLUSH_MS = 2000;
/** A robot check answers HTTP 200 with a waiting page. Only the whole title names it. Never try to pass it. */
const WAITING = ["One moment, please..."];
const titleOf = (html) =>
  (html.match(/<title[^>]*>([\s\S]*?)<\/title>/i)?.[1] ?? "").replace(/\s+/g, " ").trim();

/** What was read, so that a person can tell an odd page from a changed fact. */
function seen(response, html) {
  const title = mask(titleOf(html).replace(/https?:\/\/[^\s"<>]+/gi, bare)).slice(0, 80);
  return `last answer: ${Buffer.byteLength(html)} bytes, title "${title}", from ${bare(response.url)}`;
}

/**
 * The saved copy, else a new one. A saved copy that lacks some of the `words` is asked again: a
 * login page saved on a bad network must not fail later runs. When that site refuses or is silent,
 * the saved copy stays, and so does its problem. A new answer that lacks a word is asked again.
 * `null` when the page was not read: `lost` then says why. `notes[url]`: what was read of a page that
 * lacks a word.
 */
async function page(url, file, again, headers, lost, words, notes) {
  const lacks = (raw) => {
    const text = norm(raw);
    return words.some((w) => !text.includes(norm(w)));
  };
  const stale = !again && lacks(saved(file));
  const wrong = (got) => got.text === undefined || lacks(got.text);
  if (again || stale) {
    let worded; // what was read in the last answer that had words
    const answer = await download(
      url,
      { headers },
      async (r) => {
        const html = await r.text();
        const got = { ...read(html), seen: seen(r, html) };
        const title = titleOf(html);
        if (WAITING.includes(title) && wrong(got)) return { refused: `a waiting page, title "${title}"` };
        if (got.text !== undefined) worded = got.seen;
        return got;
      },
      wrong,
    );
    const got = answer.value ?? answer;
    if (answer.value && wrong(got)) {
      const tries = `${answer.tries} ${answer.tries === 1 ? "try" : "tries"}`;
      notes[url] = `${tries}; ${got.seen}${answer.later ? `; later tries failed: ${answer.later}` : ""}`;
      if (got.dead && worded) notes[url] += `; an earlier answer had words: ${worded}`;
    }
    if (got.text === undefined) {
      if (stale && got.down) {
        notes[url] = `from the saved copy; the site was not read now: ${got.down}`;
        return saved(file);
      }
      lost.push({ url, ...got });
      if (got.down) notChecked("check-guide", url, got.down);
      return null;
    }
    fs.writeFileSync(file, got.text);
  }
  return saved(file);
}

const strings = (words) => words.flat().filter((w) => typeof w === "string");
const chapterUrl = (c) => `${BASE}/${c}.html`;
async function guide(lists, refresh, lost, notes) {
  fs.mkdirSync(CACHE, { recursive: true });
  const out = {};
  for (const c of CHAPTERS) {
    const f = path.join(CACHE, `${c}.txt`);
    const words = strings(lists.flat().filter((q) => q.chapter === c).map((q) => q.quote));
    out[c] = await page(chapterUrl(c), f, refresh || !fs.existsSync(f), {}, lost, words, notes);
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
async function officialPages(lists, refresh, lost, notes) {
  fs.mkdirSync(OFFICIAL, { recursive: true });
  const out = {};
  for (const url of new Set(lists.flat().flatMap((q) => [q.source, q.also?.source, q.now?.source]).filter(official))) {
    const f = path.join(OFFICIAL, `${createHash("sha256").update(url).digest("hex").slice(0, 16)}.txt`);
    const fresh = fs.existsSync(f) && Date.now() - fs.statSync(f).mtimeMs < PAGE_DAYS * DAY_MS;
    const words = strings(lists.flat().flatMap((q) => [q, q.also, q.now].filter((x) => x?.source === url).map((x) => x.proof ?? [])));
    out[url] = await page(url, f, refresh || !fresh, { "user-agent": "paperbeaver" }, lost, words, notes);
  }
  return out;
}

/** Problems of a fact newer than the guide: `{ source, checked, proof }`. */
function proven(fact, pages, today, maxDays) {
  const words = pages[fact.source] == null ? "" : norm(pages[fact.source]);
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
      if (!words.includes(norm(p))) out.push(`"${p.slice(0, 70)}" is not on ${fact.source}`);
  return out;
}

const IN = "(?:the )?(Alberta|British Columbia|Manitoba|New Brunswick|Newfoundland and Labrador|" +
  "Northwest Territories|Nova Scotia|Nunavut|Ontario|Prince Edward Island|Quebec|Saskatchewan|Yukon)";
const OPPOSITION = "official opposition|leader of the opposition";
const LEADER = "leader of the (?:official )?opposition|official opposition leader";
/** The office questions that can be checked: [question, office, the words a proof says for it]. */
const ASKS = [
  ["Who is Canada's Sovereign today", "Sovereign", "king of|queen of|sovereign"],
  ["Who is the Governor General of Canada", "Governor General"],
  ["Who is the Prime Minister of Canada", "Prime Minister"],
  ["Which party forms the federal government of Canada", "Prime Minister"],
  ["Which party is the Official Opposition in the House of Commons", "Official Opposition", OPPOSITION],
  [`Which party is the Official Opposition in ${IN}`, "Official Opposition", OPPOSITION],
  [`Who leads the Official Opposition in ${IN}`, "Leader of the Opposition", LEADER],
  ["Who is the Mayor of (Toronto)", "Mayor"],
  [`Who is the Premier of ${IN}`, "Premier"],
  [`Who is the Lieutenant Governor of ${IN}`, "Lieutenant Governor"],
  [`Who is the Commissioner of ${IN}`, "Commissioner"],
  [`Who is the Speaker of the Legislative Assembly of ${IN}`, "Speaker"],
];
/** A capital word right before a name is part of a longer name, unless it is one of these. */
const BEFORE_A_NAME = new Set((
  "the his her honour honourable excellency majesty right hon dr mr mrs ms premier mayor governor general " +
  "minister speaker commissioner leader opposition mla mha mpp " +
  "canada alberta columbia manitoba brunswick labrador territories scotia nunavut ontario island quebec " +
  "saskatchewan yukon toronto"
).split(" "));

/** The same letters, whatever the accents, quotes, dashes, "&" and spaces. Case stays. */
const fold = (s) =>
  s.normalize("NFKD").replace(/\p{M}/gu, "").replace(/[‘’`]/g, "'").replace(/[‐-―]/g, "-")
    .replace(/&/g, "and").replace(/\s+/g, " ");
const escaped = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
/** Whole words only: "II" is not in "Charles III", and "Premier" is not in "Premiers". */
const whole = (words, flags) => new RegExp(`(?<![\\p{L}\\p{N}])(?:${words})(?![\\p{L}\\p{N}])`, `u${flags}`);

/** The pattern of a whole name, as "First Last" or "Last, First", with initials between. */
function nameOf(answer) {
  const words = fold(answer).replace(/^the /i, "").split(" ").map(escaped);
  const join = (w) => w.join(" (?:\\p{L}\\. ?)*");
  const forms = [join(words), ...words.slice(1).map((_, i) => `${join(words.slice(i + 1))}, ${join(words.slice(0, i + 1))}`)];
  return `(?<![\\p{L}\\p{N}'-])(?:${forms.join("|")})(?![\\p{L}\\p{N}-])`;
}

/** "Close to the name": at most this many characters before or after it, also across lines. */
const CLOSE = 80;
/**
 * The listed possible signs that a holder may have left, with "past <office>" (see mayHaveLeft) and
 * a past date range. A wording that is not here is not seen.
 */
const SIGNS = [
  "resign(?:s|ed|ing|ation)?", "retir(?:e|es|ed|ing|ement)", "step(?:s|ped|ping)? (?:down|back|aside)",
  "replac(?:e|es|ed|ing)", "succeed(?:s|ed|ing)?", "remov(?:e|es|ed|ing|al)", "ended", "expired", "died",
  "the late", "acting", "interim", "outgoing", "until", "no longer", "(?:left|leaves|leaving) office",
  "former(?:ly)?", "ex-(?!officio)(?=\\p{L})",
];
const MONTH =
  "(?:jan(?:uary)?|feb(?:ruary)?|mar(?:ch)?|apr(?:il)?|may|june?|july?|aug(?:ust)?|sep(?:t(?:ember)?)?|" +
  "oct(?:ober)?|nov(?:ember)?|dec(?:ember)?)\\.?";
const YEAR = "(?:19|20)\\d\\d";
/** A date with its day: "May 24, 2023", "24 May 2023" or "2023-05-24". */
const FULL = `(?:${MONTH} \\d{1,2},? ${YEAR}|\\d{1,2} ${MONTH},? ${YEAR}|${YEAR}-\\d\\d-\\d\\d)`;
const TO = " ?(?:-|to|until) ?";
/** Letters after a name, such as "O.C." or "AOE". They are taken off before the name is read. */
const POST = "(?:, ?(?:\\p{Lu}\\.){2,}|,? (?:AOE|OC|OM|ONL|SOM|OBC|OQ|CM|KC|QC|ECA|MLA|MHA|MPP)(?!\\p{L}))+";
const HONOURS = "(?:(?:the|his|her|honou?rable|honour|hon\\.|right|dr\\.|mr\\.|mrs\\.|ms\\.) )*";

/** True when a full date is before today. */
function past(date, today) {
  const iso = date.match(/^(\d{4})-(\d\d)-(\d\d)$/);
  const at = iso ? date : new Date(`${date.replace(/\.|(?<=Sep)t\b/gi, "")} UTC`).toISOString().slice(0, 10);
  return at < today;
}

/**
 * The words of one line that prove that the holder left, for this name and this office. Only two
 * forms count: "former" or "ex-" directly before the office and the name, or a stated end of the
 * term in the past with "served", "term", "in office" or "held office". A date range alone, or a
 * possessive ("former Premier Ada Someone's father"), proves nothing.
 */
function saysLeft(line, name, { words, place }, today) {
  // Every form below has one of these words. Most lines have none, and the patterns are slow to build.
  if (!/former|ex-|served|office|term/i.test(line)) return;
  const at = place === "Canada" ? "" : escaped(place);
  const office = `(?<!(?:deputy|vice)[ -])(?:${at && `(?:${at} )?`}(?:${words})${at && `(?: of (?:the )?${at})?`})(?![\\p{L}'-])`;
  const as = `(?: as (?:the )?${office})`;
  const tenure = "(?:served|held office|(?:was )?in office)";
  const last = `(${FULL})(?=\\)?\\s*(?:$|[.;|]))`;
  const dates = `(?:(?:from )?${FULL}${TO}|(?:to|until) )${last}`;
  // Group 1 is the name. Group 2, when there is one, is the day the term ended.
  for (const pattern of [
    `(?<![\\p{L}-])(?:former |ex-)${office} ${HONOURS}(${name})(?!')`,
    `(${name}),? ${tenure}${as},? ${dates}`,
    `${office},? ${HONOURS}(${name}),? ${tenure},?:? ${dates}`,
    `(${name})'s term${as}? (?:ended|expired)(?: on)? ${last}`,
    `term of (${name})${as}? (?:ended|expired)(?: on)? ${last}`,
  ]) {
    for (const m of line.matchAll(new RegExp(pattern, "dgiu")))
      // After "former" and the office, the name starts where it stands.
      if (!m[2] || (wholeName(line, m.indices[1][0]) && past(m[2], today))) return m[0];
  }
}

/**
 * The words around the name, or around the surname with the office, that hold a possible sign. The
 * text is the whole page, so a heading and the line below it, or the cells of a table row, are read
 * together. A person must look.
 */
function mayHaveLeft(text, answer, { words }, today) {
  const offices = `${words}|premier|mayor|speaker|commissioner|governor|minister|leader|president`;
  const sign = new RegExp(
    `(?<!\\p{L})(?:${SIGNS.join("|")}|past (?:[\\p{L}'-]+ )?(?:${offices}))(?!\\p{L})`,
    "iu",
  );
  // A range that ends with a full date is over after that day. One with a year or a month only, in
  // that year. Two full dates side by side, as in two cells of a row, are a range too.
  const end = `(${FULL}|(?:${MONTH},? )?${YEAR})`;
  const ranges = new RegExp(`(?:(?<!\\d)${YEAR}(?:-\\d\\d-\\d\\d)?\\)?${TO}|${FULL} (?=${FULL}))${end}(?!\\d)`, "giu");
  const full = new RegExp(`^${FULL}$`, "iu");
  const over = (date) => (full.test(date) ? past(date, today) : Number(date.slice(-4)) <= Number(today.slice(0, 4)));
  // "Charles III" has no surname without its number.
  const parts = fold(answer).split(" ");
  const surname = parts.slice(/^[IVX]+$/.test(parts.at(-1)) ? -2 : -1).join(" ");
  const office = whole(words, "i");
  for (const [mention, needsOffice] of [[nameOf(answer), false], [whole(escaped(surname), "").source, true]]) {
    for (const m of text.matchAll(new RegExp(mention, "giu"))) {
      const close = text.slice(Math.max(0, m.index - CLOSE), m.index + m[0].length + CLOSE);
      if (needsOffice && !office.test(close)) continue;
      if (sign.test(close) || [...close.matchAll(ranges)].some((r) => over(r[1]))) return close.trim();
    }
  }
}

/**
 * The words of a page that say, or may say, that the holder has left. The old proof line can stay on
 * such a page. `page` keeps its lines: a proof of a departure is read on one line only.
 */
function gone(page, answer, ask, today) {
  const name = nameOf(answer);
  // "u" alone for the letters after the name: "i" would take any short word for them.
  const post = new RegExp(`(${name})${POST}`, "gu");
  const lines = page.split("\n").map((l) => fold(l).replace(post, "$1"));
  for (const line of lines) {
    const left = saysLeft(line, name, ask, today);
    if (left) return { left };
  }
  const maybe = mayHaveLeft(lines.join(" "), answer, ask, today);
  return maybe ? { maybe } : {};
}

/**
 * True when `text` holds this whole name: every word of it, in order, with initials allowed
 * between ("Anita R. Neville"), or as "Last, First". A name inside a longer name does not count:
 * "Conservative Party" is not in "Progressive Conservative Party".
 */
function names(text, answer) {
  return [...text.matchAll(new RegExp(nameOf(answer), "gu"))].some((m) => wholeName(text, m.index));
}

/** False when the name at `index` is the end of a longer name. */
function wholeName(text, index) {
  const before = text.slice(0, index).replace(/(?:(?<!\p{L})\p{Lu}\. )+$/u, "").match(/([\p{L}'-]+) $/u)?.[1];
  return !before || !/^\p{Lu}/u.test(before) || BEFORE_A_NAME.has(before.toLowerCase());
}

/** The office and the place a question asks about, or `null` when it cannot be told. */
function asked(question) {
  for (const [pattern, office, words = office] of ASKS) {
    const m = question.match(new RegExp(`^${pattern}\\?$`));
    if (m)
      return {
        office,
        words,
        place: m[1] ?? "Canada",
        // "Deputy Premier" and "former Mayor" are other offices.
        says: new RegExp(`(?<!(?:deputy|former|vice)[ -])${whole(words, "").source}`, "iu"),
      };
  }
  return null;
}

/** A legislature's own site says its place, so its pages need not. The exact host, or its www form. */
const OWN_SITES = { "assembly.nl.ca": "Newfoundland and Labrador" };

/**
 * Where the proof does not say what an office question says: the full name of the holder or the
 * party, together with the office, and the place. Each page of the question must say all three,
 * but a legislature's own site need not say its place.
 */
function unsaid(q, pages, today, doubts) {
  const name = q.answers?.[0] ?? "";
  const ask = asked(q.q ?? "");
  if (!ask) return ["cannot tell the office and the place from the question"];
  const out = [];
  const party = /\b(party|bloc)\b/i.test(name);
  if (party !== q.q.startsWith("Which party")) out.push(`${name} is not a ${party ? "person" : "party"}`);
  const place = ask.place === "Canada" ? undefined : ask.place.toLowerCase().replaceAll(" ", "-");
  if (q.place !== place) out.push(`the place is ${q.place ?? "not set"}, and the question asks about ${ask.place}`);
  for (const fact of [q, q.also].filter(Boolean)) {
    const page = fact === q ? "" : " (second page)";
    const proof = (fact.proof ?? []).filter((p) => typeof p === "string").map(fold);
    const named = proof.filter((p) => names(p, name));
    if (!named.length) out.push(`no proof names ${name}${page}`);
    else if (!named.some((p) => ask.says.test(p))) out.push(`no proof names ${name} as ${ask.office}${page}`);
    const { left, maybe } = !party && pages[fact.source] ? gone(pages[fact.source], name, ask, today) : {};
    const quoted = (words) => `"${mask(words).slice(0, 200)}" on ${fact.source}`;
    if (left) out.push(`the page says ${name} no longer holds the office: ${quoted(left)}`);
    if (maybe) doubts[q.id] ??= `the page may say ${name} no longer holds the office: ${quoted(maybe)}`;
    const host = URL.canParse(fact.source) ? new URL(fact.source).hostname.replace(/^www\./, "") : "";
    if (OWN_SITES[host] !== ask.place && !proof.some((p) => whole(ask.place, "i").test(p)))
      out.push(`no proof names ${ask.place}${page}`);
  }
  return out;
}

/**
 * `text`: guide chapters. `pages`: official pages, with the lines that `pageText` made. `null`: not
 * read. `doubts[id]` gets why an office question must be looked at by a person: not a problem.
 */
export function problems(topic, list, text, pages = {}, today = new Date().toISOString().slice(0, 10), doubts = {}) {
  const out = [];
  const chapters = {};
  const chapter = (c) => (chapters[c] ??= norm(text[c]));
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
      if (q.also) for (const m of proven({ ...q.also, checked: q.checked }, pages, today, OFFICE_DAYS)) say(q, `also: ${m}`);
      if (LATE_LISTS[q.source] && LATE_LISTS[q.also?.source])
        say(q, `needs a second source: ${LATE_LISTS[q.also.source]} can be months late`);
      for (const m of unsaid(q, pages, today, doubts)) say(q, m);
      continue;
    }
    if (!CHAPTERS.includes(q.chapter)) say(q, `unknown chapter ${q.chapter}`);
    else if (!q.quote || q.quote.length < 20) say(q, "quote needs 20 or more characters");
    else if (text[q.chapter] !== null && !chapter(q.chapter).includes(norm(q.quote))) say(q, `quote not in ${q.chapter}: "${q.quote.slice(0, 70)}" (${chapterUrl(q.chapter)})`);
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
const claim = (q) => JSON.stringify([q.quote, q.proof, q.source, q.chapter, q.checked, q.now, q.also]);
/** The claims at a commit, by default the base. `null` when they cannot be read. */
function claimsAt(commit) {
  try {
    const { ref, git } = base();
    const at = commit ?? ref;
    const files = git("ls-tree", "--name-only", at, "--", "web/src/exam/questions/").split("\n");
    const all = files.filter((f) => f.endsWith(".json")).flatMap((f) => JSON.parse(git("show", `${at}:${f}`)));
    return new Map(all.map((q) => [q.id, claim(q)]));
  } catch {
    return null;
  }
}

/** The claims that the pull request of this push to main was green with. `null` in every other run. */
function provenClaims() {
  const { GITHUB_EVENT_NAME: event, GITHUB_REF: branch, CHECK_PROVEN: head } = process.env;
  if (event !== "push" || branch !== "refs/heads/main" || !/^[0-9a-f]{40}$/.test(head ?? "")) return null;
  return claimsAt(head);
}

/** A line, and in CI a warning on the run. GitHub reads "%" as the start of a code. */
function warn(line) {
  console.log(line);
  if (process.env.GITHUB_ACTIONS) console.log(`::warning title=check-guide::${line.replaceAll("%", "%25")}`);
}

/** Why the run cannot pass although nothing is known to be wrong. `unread`: `{ name, q, why, refused }`. */
function held(unread, down) {
  const out = [];
  if (unread.length) {
    const before = claimsAt();
    const proven = provenClaims();
    if (!before) out.push("cannot read the base, so a new or changed question could be among those not checked");
    else
      for (const { name, q, why, refused } of unread) {
        if (before.get(q.id) === claim(q)) continue;
        if (refused && proven?.get(q.id) === claim(q)) {
          const line = `NOT CHECKED NOW, read in the pull request: ${name}`;
          warn(line);
        } else out.push(`${name} is new or changed, and ${why}`);
      }
  }
  if (unread.length > MAX_UNREAD)
    out.push(`${unread.length} questions were not checked, more than the limit of ${MAX_UNREAD}`);
  if (net.asked && !net.answered) out.push("no site answered: is the network up?");
  if (down.size && weekly()) out.push("the weekly run needs every page");
  return out;
}

async function main() {
  // Never a pass: a run that is cut off has checked nothing for sure.
  let over = false;
  setTimeout(() => {
    over = true;
    console.log(`STOP: the guide check ran longer than ${LIMIT_MS / 60_000} minutes. Nothing counts as checked: run it again.`);
    setTimeout(() => process.exit(3), FLUSH_MS);
    flushed().then(() => process.exit(3));
  }, LIMIT_MS).unref();
  const args = process.argv.slice(2);
  const only = args.filter((a) => !a.startsWith("--"));
  const files = fs.readdirSync(DIR).filter((f) => f.endsWith(".json")).sort();
  const lists = files.map((f) => JSON.parse(fs.readFileSync(path.join(DIR, f), "utf8")));
  const lost = [];
  const notes = {};
  const text = await guide(lists, args.includes("--refresh"), lost, notes);
  const pages = await officialPages(lists, args.includes("--refresh"), lost, notes);
  const down = new Set(lost.filter((x) => x.down).map((x) => x.url));
  const dead = new Set(lost.filter((x) => x.dead).map((x) => x.url));
  if (![...Object.values(text), ...Object.values(pages)].some((t) => t !== null) && down.size) {
    console.error("check-guide: no page could be read. Nothing was checked.");
    await flushed();
    process.exit(3);
  }
  const urls = (q) => [q.chapter && chapterUrl(q.chapter), q.also?.source, q.source, q.now?.source];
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
    const doubts = {};
    const p = problems(topic, list, text, pages, undefined, doubts);
    bad.push(...p);
    n += list.length;
    const skipped = new Set();
    for (const q of list) {
      const url = urls(q).find((u) => down.has(u));
      let why = url && `its page was not read: ${url}`;
      // One page that may be months late proves nothing alone: that must not read as fine.
      const lone = topic === "office" && LATE_LISTS[q.source] && !q.also;
      if (lone) {
        warn(`NOT CHECKED: ${topic}/${q.id}: no second official page, and ${LATE_LISTS[q.source]} can be months late`);
        why ??= "it has no second official page";
      }
      const doubt = doubts[q.id];
      if (doubt) {
        warn(`NOT CHECKED: ${topic}/${q.id}: ${doubt}`);
        why ??= doubt;
      }
      if (why) {
        // A refused row, or one with a doubt that came up after its pull request, can lean on the
        // pull request: it was read there. A row with no second page was never read.
        unread.push({ name: `${topic}/${q.id}`, q, why, refused: Boolean(url || doubt) && !lone });
        skipped.add(q.id);
      }
    }
    const clean = list.filter((q) => !skipped.has(q.id) && !urls(q).some((u) => dead.has(u)) && !p.some((x) => x.startsWith(`${topic}/${q.id}: `))).length;
    if (topic === "office") onPage += clean;
    else quoted += clean;
    console.log(`${topic}: ${list.length} questions${p.length ? `, ${p.length} problem(s)` : ""}`);
  }
  if (!n) bad.push(`no topic named ${only.join(", ")}: nothing was checked`);
  for (const b of bad) console.log(`✗ ${b}`);
  for (const [url, note] of Object.entries(notes)) console.log(`read ${url}: ${note}`);
  if (net.asked && !net.answered) await askOthers([chapterUrl(CHAPTERS[0]), ...Object.keys(pages)]);
  const stop = held(unread, down);
  for (const h of stop) console.log(`STOP: ${h}`);
  console.log(
    `${quoted + onPage} of ${n} questions have their quote found: ${quoted} in the guide, ` +
      `${onPage} on an official page${unread.length ? `, ${unread.length} not checked` : ""}. ${bad.length} problem(s)`,
  );
  await flushed();
  // A run that the time limit stopped never passes.
  process.exit(over ? 3 : bad.length ? 1 : stop.length ? 3 : 0);
}
if (process.argv[1] && fs.realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) await main();
