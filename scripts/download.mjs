// How the guide check and the audio check ask a website, and when a refused page may pass.
// A page that refuses (403, 429, 5xx) or does not answer is tried 3 times, then it is NOT CHECKED
// and its site is not asked again in this run. Any other bad answer (404, 410) is a problem.
// One run is one process: the silent sites and the counts below live as long as that process.
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = path.join(path.dirname(fileURLToPath(import.meta.url)), "..");
const TRIES = 3;
/** The wait before the second try; twice this before the third. Tests set 0. */
const WAIT_MS = Number(process.env.CHECK_GUIDE_WAIT_MS ?? 5000);

/** Sites that did not answer in this run: they are not asked again. */
const silent = new Set();
/** Whether any request was made, and whether any got an answer: none at all means no network. */
export const net = { asked: false, answered: false };

/** `take(response)`, or `dead` (the page is gone or wrong) or `down` (the site refuses or is silent). */
export async function download(url, options, take) {
  const { host } = new URL(url);
  if (silent.has(host)) return { down: `not asked again: ${host} did not answer` };
  let why;
  for (let i = 0; i < TRIES; i++) {
    if (i) await new Promise((r) => setTimeout(r, i * WAIT_MS));
    try {
      net.asked = true;
      const r = await fetch(url, { ...options, signal: AbortSignal.timeout(40_000) });
      net.answered = true;
      if (r.ok) return { value: await take(r) };
      why = `HTTP ${r.status}`;
      if (![403, 429].includes(r.status) && r.status < 500) return { dead: why };
    } catch (e) {
      why = e.cause?.code ?? e.message;
    }
  }
  silent.add(host);
  return { down: why };
}

/**
 * No site answered so far. With saved pages, a run may ask only one site, and that site can be the
 * silent one. So up to 3 other sites are asked: any answer, also a refusal, means the network is up.
 */
export async function askOthers(urls) {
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

/** Printed at once: a run that is cut off still shows why. */
export function notChecked(title, url, why) {
  const line = `NOT CHECKED: ${url} (${why})`;
  console.log(line);
  if (process.env.GITHUB_ACTIONS) console.log(`::warning title=${title}::${line}`);
}

/**
 * Reads the files of the base. CI sets CHECK_BASE to the last commit on main that passed: a bad
 * item that is on main already must not look old. Else the base of the pull request or merge
 * group, or the commit before the push; else origin/main. Returns `git(...args)` with that ref, or throws when it cannot be read.
 */
export function base() {
  const file = process.env.GITHUB_EVENT_PATH;
  const event = file ? JSON.parse(fs.readFileSync(file, "utf8")) : {};
  const named = event.pull_request?.base?.sha ?? event.merge_group?.base_sha ?? event.before ?? "origin/main";
  const ref = process.env.CHECK_BASE || named;
  const git = (...a) => execFileSync("git", ["-C", ROOT, ...a], { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] });
  return { ref, git };
}

/** The weekly run has no one waiting on it: there, a page that was not read is a failure. */
export const weekly = () => process.env.GITHUB_EVENT_NAME === "schedule";
