#!/usr/bin/env node
// Checks every process in engine/processes: its shape and, with --live, that each quote is on its page.
//   node scripts/check-processes.mjs          shape only
//   node scripts/check-processes.mjs --live   also fetch each source URL once
// Exit 0: all pass. Exit 1: problems or CHANGED pages. Exit 3: only UNREACHABLE pages.
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { pageText, norm } from "./check-guide.mjs";
import { bare, noIp } from "./download.mjs";

const DIR = path.join(path.dirname(fileURLToPath(import.meta.url)), "..", "engine/processes");
const HOSTS = ["canada.ca", "ircc.canada.ca", "cic.gc.ca", "elections.ca", "ontario.ca"];
const KEBAB = /^[a-z0-9]+(-[a-z0-9]+)*$/;

const bad = [];
const quotes = new Map(); // url -> [{ where, quote }]
const seen = new Set();
const text = (v) => typeof v === "string" && v.trim() !== "";
const list = (v) => Array.isArray(v) && v.length > 0;

function allowed(url) {
  try {
    const u = new URL(url);
    return u.protocol === "https:" && HOSTS.includes(u.hostname.replace(/^www\./, ""));
  } catch {
    return false;
  }
}

function checkItem(where, item) {
  const say = (m) => bad.push(`${where}/${item?.id ?? "?"}: ${m}`);
  if (!KEBAB.test(item?.id ?? "")) say("id must be kebab-case");
  if (!text(item?.title) || item.title.length >= 90) say("title needs 1 to 89 characters");
  if (!text(item?.how)) say("how is missing");
  if (typeof item?.owner_only !== "boolean") say("owner_only must be true or false");
  if (item?.if !== undefined && !text(item.if)) say("if must be a phrase");
  if (!list(item?.sources)) return say("needs a source");
  for (const s of item.sources) {
    if (!text(s.title)) say("source title is missing");
    if (!allowed(s.url)) say(`host not allowed: ${s.url}`);
    else if (!text(s.quote) || s.quote.length < 20 || s.quote.length > 120) say(`quote needs 20 to 120 characters: ${s.quote}`);
    else quotes.set(s.url, [...(quotes.get(s.url) ?? []), { where: `${where}/${item.id}`, quote: s.quote }]);
  }
}

function checkFile(file) {
  let p;
  try {
    p = JSON.parse(fs.readFileSync(path.join(DIR, file), "utf8"));
  } catch (e) {
    return bad.push(`${file}: ${e.message}`);
  }
  const say = (m) => bad.push(`${file}: ${m}`);
  if (p.id !== file.replace(/\.json$/, "")) say("id must match the file name");
  if (!text(p.title)) say("title is missing");
  if (!list(p.aliases)) say("aliases are missing");
  if (!/^\d{4}-\d\d-\d\d$/.test(p.checked ?? "")) say("checked needs a date");
  if (!list(p.steps)) return say("steps are missing");
  for (const step of p.steps) {
    if (!KEBAB.test(step.id ?? "") || !text(step.title) || !list(step.items)) say(`step ${step.id}: needs id, title and items`);
    for (const id of [`${file} step ${step.id}`, ...(step.items ?? []).map((i) => `${file} item ${i.id}`)]) {
      if (seen.has(id)) say(`duplicate ${id}`);
      seen.add(id);
    }
    for (const item of step.items ?? []) checkItem(p.id, item);
  }
}

async function live() {
  const count = { OK: 0, CHANGED: 0, UNREACHABLE: 0 };
  for (const [url, wanted] of quotes) {
    let status = "OK";
    let detail = "";
    let missing = [];
    try {
      const r = await fetch(url, { headers: { "user-agent": "paperbeaver" }, signal: AbortSignal.timeout(20_000) });
      if (r.status === 404 || r.status === 410) [status, detail] = ["CHANGED", ` (HTTP ${r.status})`];
      else if (!r.ok) [status, detail] = ["UNREACHABLE", ` (HTTP ${r.status})`];
      else if (!allowed(r.url)) [status, detail] = ["CHANGED", ` (redirects to ${bare(r.url)})`];
      else {
        const page = norm(pageText(await r.text()));
        missing = wanted.filter((w) => !page.includes(norm(w.quote)));
        if (missing.length) status = "CHANGED";
      }
    } catch (e) {
      [status, detail] = ["UNREACHABLE", ` (${noIp(e.cause?.code ?? e.message)})`];
    }
    count[status] += 1;
    console.log(`${status} ${url}${detail}`);
    for (const m of missing) console.log(`  ✗ ${m.where}: "${m.quote}"`);
  }
  console.log(`${quotes.size} URLs: ${count.OK} OK, ${count.CHANGED} CHANGED, ${count.UNREACHABLE} UNREACHABLE`);
  return count;
}

const files = fs.readdirSync(DIR).filter((f) => f.endsWith(".json")).sort();
if (!files.length) bad.push("no process files");
files.forEach(checkFile);
for (const b of bad) console.log(`✗ ${b}`);
const count = process.argv.includes("--live") ? await live() : null;
if (!count) console.log(`${files.length} processes, ${bad.length} problem(s)`);
process.exit(bad.length || count?.CHANGED ? 1 : count?.UNREACHABLE ? 3 : 0);
