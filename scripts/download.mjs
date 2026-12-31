// How the guide check and the audio check ask a website, and when a refused page may pass.
// A page that refuses (403, 429, 5xx), does not answer, or that `take` calls `refused` (a robot's
// waiting page) is tried 3 times, then it is NOT CHECKED and its site is not asked again in this run.
// Any other bad answer (404, 410) is a problem.
// An answer that the caller calls odd (a page without its fact) is asked again in the same 3 tries.
// A site that answered with such a page is not silent: its other pages are still asked.
// One run is one process: the silent sites and the counts below live as long as that process.
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = path.join(path.dirname(fileURLToPath(import.meta.url)), "..");
const TRIES = 3;
/** The wait before the second try; twice this before the third. Tests set 0. */
const WAIT_MS = Number(process.env.CHECK_GUIDE_WAIT_MS ?? 5000);
/** The most time that one run adds by asking again after odd answers, waits included. */
const AGAIN_MS = Number(process.env.CHECK_GUIDE_AGAIN_MS ?? 60_000);
let added = 0;

/**
 * Words that a website or the network sent, masked. They can hold the IP address of this computer,
 * in any form, so no form is looked for: every digit is "#", and every run of hex digits and colons
 * with two or more colons is cut. Percent forms (and numeric HTML ones) are decoded first. Text that
 * cannot be decoded is not printed at all.
 * A decoded line break could start a new log line, so control characters and line separators become
 * spaces. GitHub runs "::name::" at the start of a line, which the colon cut removes, and "##[name]"
 * anywhere, which is split here.
 * Known limits: hex letters of an address can stay ("0xCB007107", a dashed IPv6 host name).
 * Known limits: named entities such as "&colon;" are not decoded.
 */
export function mask(words) {
  let s = String(words);
  const encoded = /%[0-9a-f]{2}|&#x?[0-9a-f]+;/i;
  for (let i = 0; i < 5 && encoded.test(s); i++) {
    try {
      s = s.replace(/&#(x?)([0-9a-f]+);/gi, (_, x, n) => String.fromCodePoint(parseInt(n, x ? 16 : 10)));
      if (/%[0-9a-f]{2}/i.test(s)) s = decodeURIComponent(s);
    } catch {
      return "(text that cannot be decoded)";
    }
  }
  if (encoded.test(s)) return "(text that cannot be decoded)";
  return s.normalize("NFKC").replace(/[\p{Cc}\u2028\u2029]/gu, " ").replace(/[0-9a-f]*(?::[0-9a-f]*){2,}/gi, "(cut)")
    .replace(/\p{Nd}/gu, "#").replace(/##\[/g, "## [");
}

/** An error's code, such as ENOTFOUND, as it is. Any other error words are masked. */
export function errorText(e) {
  const code = e.cause?.code;
  return /^[A-Z][A-Z0-9_]*$/.test(code ?? "") ? code : mask(code ?? e.message);
}

/** The addresses from our own files that were asked: they print as we wrote them. */
const own = new Map();
const hostAndPath = (u) => `${u.protocol}//${u.host}${u.pathname}`;

/** Sites that did not answer in this run: they are not asked again. */
const silent = new Set();
/** Whether any request was made, and whether any got an answer: none at all means no network. */
export const net = { asked: false, answered: false };

/**
 * `take(response)`, or `dead` (the page is gone or wrong) or `down` (the site refuses or is silent).
 * A `value` with `refused` counts as a refusal. `odd(value)` says that an answer must be asked again.
 * The last odd `value` is returned when no better one comes, never `down`: `tries` counts the
 * requests, `later` says why the last ones failed.
 */
export async function download(url, options, take, odd) {
  const { host } = new URL(url);
  own.set(hostAndPath(new URL(url)), url);
  if (silent.has(host)) return { down: `not asked again: ${host} did not answer` };
  let why;
  let last;
  let tries = 0;
  while (tries < TRIES) {
    const wait = tries * WAIT_MS;
    const again = last !== undefined;
    const left = again ? AGAIN_MS - added - wait : Infinity;
    if (left <= 0) break;
    const start = Date.now();
    if (wait) await new Promise((r) => setTimeout(r, wait));
    tries++;
    try {
      net.asked = true;
      const r = await fetch(url, { ...options, signal: AbortSignal.timeout(Math.min(40_000, left)) });
      net.answered = true;
      if (r.ok) {
        const value = await take(r);
        if (value?.refused)
          why = value.refused; // a robot waiting page: the same as a 403
        else if (!odd?.(value)) return { value, tries };
        else {
          last = { value };
          why = undefined;
        }
      } else {
        why = `HTTP ${r.status}`;
        if (![403, 429].includes(r.status) && r.status < 500) return { dead: why };
      }
    } catch (e) {
      why = errorText(e);
    } finally {
      if (again) added += Date.now() - start;
    }
  }
  if (!last) silent.add(host);
  return last ? { value: last.value, tries, later: why } : { down: why };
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

/**
 * An address that a website sent, as host and path only. A bot check can put the IP address of
 * this computer in the query, so the query and the fragment are never printed. The host and the
 * path are masked, except for an address that we asked for ourselves.
 */
export function bare(address) {
  try {
    const u = new URL(address);
    return own.get(hostAndPath(u)) ?? `${u.protocol}//${mask(u.host)}${mask(u.pathname)}`;
  } catch {
    return "an address that cannot be read";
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
