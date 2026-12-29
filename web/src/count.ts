/**
 * Three anonymous counts, so the maker knows if the page helps anyone: a visit (at most one a day
 * in this browser), a finished practice round, a finished mock test. Each count is its own event
 * with a new random number and nothing that links it to another one. It never sends an answer, a
 * score, a date, a place, a tick or a page address. Full list: docs/privacy.md.
 */
import { read, works, write } from "./store";

export const KEY = "paperbeaver-count";
/** The one address the page may contact. The content security policy allows only this one. */
const TO = "https://eu.i.posthog.com/i/v0/e/";
/** A project key that can only add events. It is public by design, like in every website that counts. */
const PROJECT = "phc_sdTLzpHGoCL7cNsioAE3t5RLn9ToaHNBKKCaekpKwRZu";
const SITE = "fyodoriv.github.io";

export type Count = "visit" | "practice" | "mock";
type Saved = { off?: boolean; day?: string };
const saved = () => (read(KEY) ?? {}) as Saved;

/** The browser's own "do not track me" signals. */
export function askedNotTo(): boolean {
  const n = navigator as Navigator & { globalPrivacyControl?: boolean };
  return n.doNotTrack === "1" || n.globalPrivacyControl === true;
}
/** A "no" that the browser could not save: it holds until this page closes. */
let refused = false;
/** Nothing is counted when the browser cannot keep a "no": the learner could not say it for good. */
export const canChoose = works;
export const countingIsOn = () => !refused && saved().off !== true && !askedNotTo() && canChoose();
export function setCounting(on: boolean) {
  const { day } = saved();
  refused = !write(KEY, { ...(day && { day }), ...(!on && { off: true }) }) && !on;
}
/** "Delete my data" forgets the visit day and keeps a "no". */
export const forgetVisits = () => write(KEY, saved().off ? { off: true } : null);

/** Only the public website counts: not a copy on a computer, and not a test robot. */
const mayCount = () => location.hostname === SITE && !navigator.webdriver && countingIsOn();

function send(what: Count, more: Record<string, string> = {}) {
  if (!mayCount()) return;
  const body = {
    api_key: PROJECT,
    event: `paperbeaver.${what}`,
    distinct_id: crypto.randomUUID(),
    properties: { ...more, $process_person_profile: false, $geoip_disable: true },
  };
  // Plain text needs no extra request first. A failed count is dropped: it must never disturb a learner.
  void fetch(TO, {
    method: "POST",
    headers: { "content-type": "text/plain" },
    body: JSON.stringify(body),
    credentials: "omit",
    referrerPolicy: "no-referrer",
    keepalive: true,
  }).catch(() => {});
}

export const countRound = (mode: "practice" | "mock") => send(mode);
/** One visit a day. The day stays in this browser; only "first" or "again" is sent. */
export function countVisit(day: string) {
  if (!mayCount()) return;
  const last = saved().day;
  if (last === day || !write(KEY, { day })) return;
  send("visit", { seen: last ? "again" : "first" });
}
