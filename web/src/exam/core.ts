/**
 * The exam trainer's rules: questions, spaced review, the day plan, mock tests and the
 * score estimate. Pure functions: the time and the random source come from the caller.
 */
import economy from "./questions/economy.json";
import elections from "./questions/elections.json";
import government from "./questions/government.json";
import history from "./questions/history.json";
import justice from "./questions/justice.json";
import modern from "./questions/modern.json";
import office from "./questions/office.json";
import people from "./questions/people.json";
import regions from "./questions/regions.json";
import rights from "./questions/rights.json";
import symbols from "./questions/symbols.json";

/** The real test (canada.ca, read 2026-12-29). */
export const EXAM = { questions: 20, minutes: 45, pass: 15, tries: 3, windowDays: 30, warnMinutes: 5 };
export const GUIDE =
  "https://www.canada.ca/en/immigration-refugees-citizenship/corporate/publications-manuals/discover-canada/read-online";

interface Raw {
  id: string;
  q: string;
  /** The first answer is the right one. */
  answers: string[];
  why: string;
  level: number;
  chapter?: string;
  quote?: string;
  now?: { text: string; source: string; checked: string };
  source?: string;
  checked?: string;
  /** A second page, for a list that can be late. */
  also?: { source: string; proof: string[] };
  /** Only for people who live there. */
  place?: string;
}
export type Topic = keyof typeof BANK;
export interface Question extends Raw {
  topic: Topic;
}

const BANK = { rights, people, history, modern, government, elections, justice, symbols, economy, regions, office };
export const TOPICS: Record<Topic, string> = {
  rights: "Rights and responsibilities",
  people: "Who Canadians are",
  history: "Canada’s history",
  modern: "Modern Canada",
  government: "How Canada is governed",
  elections: "Federal elections",
  justice: "The justice system",
  symbols: "Canadian symbols",
  economy: "The economy",
  regions: "Regions and provinces",
  office: "Who holds office now",
};
export const TOPIC_IDS = Object.keys(BANK) as Topic[];
export const QUESTIONS: Question[] = TOPIC_IDS.flatMap((topic) => (BANK[topic] as Raw[]).map((q) => ({ ...q, topic })));
const BY_ID = new Map(QUESTIONS.map((q) => [q.id, q]));
export const question = (id: string) => BY_ID.get(id);

/** Where the learner lives decides which local office holders they study. */
export const PLACES = {
  toronto: "Toronto",
  ontario: "Ontario, outside Toronto",
  alberta: "Alberta",
  "british-columbia": "British Columbia",
  manitoba: "Manitoba",
  "new-brunswick": "New Brunswick",
  "newfoundland-and-labrador": "Newfoundland and Labrador",
  "northwest-territories": "Northwest Territories",
  "nova-scotia": "Nova Scotia",
  nunavut: "Nunavut",
  "prince-edward-island": "Prince Edward Island",
  quebec: "Quebec",
  saskatchewan: "Saskatchewan",
  yukon: "Yukon",
};
export type Place = keyof typeof PLACES;
/** The offices every place should have a question about, and the question ids that cover each. */
const OFFICES = {
  premier: ["premier-"],
  crown: ["lieutenant-governor-", "commissioner-"],
  opposition: ["leader-opposition-", "party-official-opposition-"],
};
export type Office = keyof typeof OFFICES;
const TERRITORIES: Place[] = ["northwest-territories", "nunavut", "yukon"];
/** Members of these legislatures sit without parties, so there is no opposition leader. */
export const NO_PARTIES: Place[] = ["northwest-territories", "nunavut"];
/** Where a person looks up a premier. */
const LEGISLATURES: Record<Place, [label: string, href: string]> = {
  toronto: ["Legislative Assembly of Ontario", "https://www.ola.org/en/members/current"],
  ontario: ["Legislative Assembly of Ontario", "https://www.ola.org/en/members/current"],
  alberta: ["Legislative Assembly of Alberta", "https://www.assembly.ab.ca/"],
  "british-columbia": ["Legislative Assembly of British Columbia", "https://www.leg.bc.ca/members"],
  manitoba: ["Legislative Assembly of Manitoba", "https://www.gov.mb.ca/legislature/"],
  "new-brunswick": ["Legislative Assembly of New Brunswick", "https://www.legnb.ca/en"],
  "newfoundland-and-labrador": ["House of Assembly", "https://www.assembly.nl.ca/"],
  "northwest-territories": [
    "Legislative Assembly of the Northwest Territories",
    "https://www.ntlegislativeassembly.ca/",
  ],
  "nova-scotia": ["Nova Scotia Legislature", "https://nslegislature.ca/"],
  nunavut: ["Legislative Assembly of Nunavut", "https://assembly.nu.ca/"],
  "prince-edward-island": ["Legislative Assembly of Prince Edward Island", "https://www.assembly.pe.ca/"],
  quebec: ["National Assembly of Québec", "https://www.assnat.qc.ca/en/"],
  saskatchewan: ["Legislative Assembly of Saskatchewan", "https://www.legassembly.sk.ca/mlas/"],
  yukon: ["Yukon Legislative Assembly", "https://yukonassembly.ca/"],
};
/**
 * Where a person looks up an office that no question covers and a legislature's home page is not
 * enough. This list names a premier and an opposition leader for every province.
 */
export const HOLDERS: [label: string, href: string] = [
  "Saskatchewan Legislative Library’s list",
  "https://www.legassembly.sk.ca/library/research-help/premiers-of-canada-and-leaders-of-opposition/",
];
/** The federal list of Lieutenant Governors and territorial Commissioners. */
export const CROWN: [label: string, href: string] = ["Governor General’s list", "https://www.gg.ca/en/node/94"];
/** A list can show a former leader here. The Assembly's page of members gives each one's posts and dates. */
const OWN_PAGE: Partial<Record<`${Place}.${Office}`, [label: string, href: string]>> = {
  "manitoba.opposition": [
    "Legislative Assembly of Manitoba, members",
    "https://www.gov.mb.ca/legislature/members/mla_bio_living.html",
  ],
};
/** The only page that named these premiers by their title refuses the hosted check. */
const UNREAD_PREMIERS: Place[] = ["prince-edward-island", "yukon"];
/** Why an office has no checked question. */
const WHY: Partial<Record<`${Place}.${Office}`, string>> = {
  "prince-edward-island.premier": "Our check could not read an official page that names them as Premier.",
  "yukon.premier": "Our check could not read an official page that names them as Premier.",
  "british-columbia.opposition": "Only one official page we could read names who holds it.",
  "prince-edward-island.opposition": "Only one official page we could read names who holds it.",
  "manitoba.opposition": "The official pages we read did not agree on who holds it.",
  "new-brunswick.opposition": "Only one official page we could read names who holds it.",
  "nunavut.crown": "We could not confirm who holds it now. The federal list may still show a former Commissioner.",
};

export interface Gap {
  office: Office;
  name: string;
  why: string;
  label: string;
  href: string;
}
/** The main offices of a place that no question covers. Read from the questions, so it follows them. */
export function gaps(place: Place, questions: Question[] = QUESTIONS): Gap[] {
  const at = place === "toronto" ? "ontario" : place;
  const names = {
    premier: "Premier",
    crown: TERRITORIES.includes(at) ? "Commissioner" : "Lieutenant Governor",
    opposition: "opposition leader",
  };
  return (Object.keys(OFFICES) as Office[])
    .filter((office) => !(office === "opposition" && NO_PARTIES.includes(at)))
    .filter((office) => !questions.some((q) => q.place === at && OFFICES[office].some((x) => q.id.startsWith(x))))
    .map((office) => {
      const premier = UNREAD_PREMIERS.includes(at) ? HOLDERS : LEGISLATURES[at];
      const [label, href] = OWN_PAGE[`${at}.${office}`] ?? { premier, crown: CROWN, opposition: HOLDERS }[office];
      const why = WHY[`${at}.${office}`] ?? "This app has no checked question for it yet.";
      return { office, name: names[office], why, label, href };
    });
}
const isPlace = (x: unknown): x is Place => typeof x === "string" && Object.hasOwn(PLACES, x);

/** What the learner knows about one question. `t` is when it was last answered, in ms. */
export interface Card {
  /** The most recent mock. After more practice, remember its contribution to the totals. */
  round?: number;
  priorMockRight?: boolean;
  /** Review days advanced since that mock, until a miss or a guess starts a new streak. */
  reviewSteps?: number;
  /** Schedule if the retained copy of this mock left this question blank. */
  practiceOnly?: { box: number; first: string; t: number; guessed: boolean };
  box: number;
  due: string;
  right: number;
  wrong: number;
  last: boolean;
  /** One random value per answer, so equal clocks on two devices cannot link unrelated attempts. */
  attempt?: number;
  /** Only for this answer. Undo has its own timestamp so it also travels between devices. */
  guess?: { on: boolean; t: number };
  /** The day the question was first answered. */
  first: string;
  t: number;
}
export interface Mock {
  round?: number;
  revision?: number;
  at: number;
  right: number;
  of: number;
}
export interface Plan {
  start: string;
  test: string;
  t: number;
}
export interface Progress {
  v: 1;
  cards: Record<string, Card>;
  mocks: Mock[];
  plan: Plan | null;
  /** Test-day items, and paperwork steps as `<guide>/<step>`. */
  ticks: Record<string, { on: boolean; t: number }>;
  place: { id: Place; t: number } | null;
}
export const EMPTY: Progress = { v: 1, cards: {}, mocks: [], plan: null, ticks: {}, place: null };

/** The questions for this learner. With no place set, only the ones for all of Canada. */
export function bank(p: Progress): Question[] {
  const here = p.place?.id;
  return QUESTIONS.filter((q) => !q.place || q.place === here || (q.place === "ontario" && here === "toronto"));
}

const DAY = /^\d{4}-\d{2}-\d{2}$/;
const DAY_MS = 86_400_000;
/** Calendar days as UTC numbers, so a clock change never moves a day. */
const dayNumber = (d: string) => Date.parse(`${d}T00:00:00Z`) / DAY_MS;
export const isDay = (d: unknown): d is string => typeof d === "string" && DAY.test(d) && !Number.isNaN(dayNumber(d));
export const addDays = (d: string, n: number) => new Date((dayNumber(d) + n) * DAY_MS).toISOString().slice(0, 10);
export const daysBetween = (a: string, b: string) => dayNumber(b) - dayNumber(a);
export function localDay(ms: number): string {
  const d = new Date(ms);
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
}
export const friendly = (d: string, year?: "numeric") =>
  new Date(`${d}T00:00:00Z`).toLocaleDateString("en-CA", {
    year,
    weekday: "short",
    month: "short",
    day: "numeric",
    timeZone: "UTC",
  });

/** Days until a question returns, by box: the more often it was right, the later. */
export const GAPS = [1, 1, 3, 7, 14];

/**
 * The time of a change. Always later than the change it replaces, so a device with a slow
 * clock can still undo what a device with a fast clock did.
 */
export const stamp = (now: number, before?: { t: number } | null) => Math.max(now, (before?.t ?? 0) + 1);

export interface Choice {
  round?: number;
  attempt?: number;
  guessed?: boolean;
}

function nextBox(box: number | undefined, guessed: boolean, early: boolean, right: boolean) {
  // A second right answer on the same day proves short memory only: the box stays.
  // A confident answer after a guess starts a new streak, with one more review tomorrow.
  const next = guessed ? 1 : (box ?? 0) + Number(!early);
  return right ? Math.min(GAPS.length - 1, next) : 0;
}

/** The card after an answer. A miss goes back to the first box and returns tomorrow. */
export function grade(card: Card | undefined, right: boolean, now: number, choice: Choice = {}): Card {
  const today = localDay(now);
  const early = card !== undefined && localDay(card.t) === today;
  const box = nextBox(card?.box, !!card?.guess?.on, early, right);
  const steps = card?.priorMockRight === undefined ? 0 : card.reviewSteps;
  const prior = card?.practiceOnly;
  const t = stamp(now, card);
  return {
    box,
    due: addDays(today, GAPS[box]),
    right: (card?.right ?? 0) + (right ? 1 : 0),
    wrong: (card?.wrong ?? 0) + (right ? 0 : 1),
    last: right,
    ...(right && typeof choice.attempt === "number" && { attempt: choice.attempt }),
    ...(right && choice.guessed === true && { guess: { on: true, t: now } }),
    ...(choice.round !== undefined
      ? {
          round: choice.round,
          ...(card && { practiceOnly: { box: card.box, first: card.first, t: card.t, guessed: !!card.guess?.on } }),
        }
      : card?.round !== undefined && {
          round: card.round,
          priorMockRight: card.priorMockRight ?? card.last,
          practiceOnly: {
            box: nextBox(prior?.box, !!prior?.guessed, !!prior && localDay(prior.t) === today, right),
            first: prior?.first ?? today,
            t,
            guessed: !!choice.guessed,
          },
          ...(right && !card.guess?.on && steps !== undefined && { reviewSteps: steps + Number(!early) }),
        }),
    first: card?.first ?? today,
    t,
  };
}
export const answer = (p: Progress, id: string, right: boolean, now: number, choice: Choice = {}): Progress => ({
  ...p,
  cards: { ...p.cards, [id]: grade(p.cards[id], right, now, choice) },
});

/** Flag a correct answer without grading it again or changing its original schedule. */
export function markGuess(p: Progress, id: string, on: boolean, now: number): Progress {
  const card = p.cards[id];
  if (!card?.last) return p;
  const guess = { on, t: stamp(now, card.guess) };
  const practiceOnly =
    card.practiceOnly && card.priorMockRight !== undefined ? { ...card.practiceOnly, guessed: on } : card.practiceOnly;
  return { ...p, cards: { ...p.cards, [id]: { ...card, guess, practiceOnly } } };
}

export function shuffle<T>(list: readonly T[], random = Math.random): T[] {
  const a = list.slice();
  for (let i = a.length - 1; i > 0; i--) {
    const j = Math.floor(random() * (i + 1));
    [a[i], a[j]] = [a[j], a[i]];
  }
  return a;
}
/** Shuffle once per attempt. The saved item keeps this order when the round resumes. */
export const options = (q: Question, random = Math.random) => shuffle(q.answers, random);

export const missed = (p: Progress) =>
  bank(p)
    .filter((q) => p.cards[q.id] && !p.cards[q.id].last)
    .map((q) => q.id);
export const unseen = (p: Progress) =>
  bank(p)
    .filter((q) => !p.cards[q.id])
    .map((q) => q.id);
const priority = (c: Card) => (!c.last || c.guess?.on ? -1 : c.box);
export function due(p: Progress, today: string, random = Math.random): string[] {
  const review = bank(p).filter((q) => p.cards[q.id]?.guess?.on || p.cards[q.id]?.due <= today);
  // The stable sort keeps the shuffled order within each priority.
  return shuffle(review, random)
    .sort((a, b) => priority(p.cards[a.id]) - priority(p.cards[b.id]))
    .map((q) => q.id);
}

export interface Today {
  review: string[];
  fresh: string[];
  /** New questions already met today. */
  met: number;
  goal: number;
}
const FRESH_MIN = 10;
/** Limit the daily goal. Extra study rounds are optional. */
const FRESH_MAX = 60;
/** A plan with no test date spreads the questions over this many days. */
const FREE_DAYS = 14;
/** New questions are planned to end this many days before the test. */
const CALM_DAYS = 2;

/** Today's work: every question that is due, and enough new ones to finish before the test. */
export function today(p: Progress, now: number, random = Math.random): Today {
  const day = localDay(now);
  const met = bank(p).filter((q) => p.cards[q.id]?.first === day).length;
  const left = unseen(p);
  const until = p.plan ? daysBetween(day, p.plan.test) : -1;
  const days = until < 0 ? FREE_DAYS : Math.max(1, until - CALM_DAYS);
  const spread = Math.ceil((left.length + met) / days);
  const goal = left.length + met === 0 ? 0 : Math.min(FRESH_MAX, Math.max(FRESH_MIN, spread));
  // Easy questions first; within a level the topics are mixed, which helps memory.
  const level = (n: number) =>
    shuffle(
      left.filter((id) => question(id)?.level === n),
      random,
    );
  const fresh = [...level(1), ...level(2)].slice(0, Math.max(0, goal - met));
  return { review: due(p, day, random), fresh, met, goal };
}

export const STUDY_BATCH = 20;

/** Keep going past the daily goal. Finish the last new questions in a shorter round. */
export function nextStudy(p: Progress, random = Math.random): string[] {
  const fresh = unseen(p);
  if (fresh.length) return shuffle(fresh, random).slice(0, STUDY_BATCH);

  // A same-day correction leaves a card in its weak box. Rest recent successes for a round.
  const oldest = shuffle(
    bank(p).map((q) => q.id),
    random,
  ).sort((a, b) => p.cards[a].t - p.cards[b].t);
  const recent = new Set(oldest.slice(-STUDY_BATCH));
  const weak = oldest
    .filter((id) => priority(p.cards[id]) < 0 || !recent.has(id))
    .sort((a, b) => priority(p.cards[a]) - priority(p.cards[b]))
    .slice(0, STUDY_BATCH / 2);
  // Leave at least half the round for older answers so every question gets another turn.
  return [...new Set([...weak, ...oldest])].slice(0, STUDY_BATCH);
}

/** A mock test: 20 different questions, at most two about who holds office. */
export function mockTest(p: Progress, random = Math.random): string[] {
  let office = 0;
  return shuffle(bank(p), random)
    .filter((q) => q.topic !== "office" || office++ < 2)
    .slice(0, EXAM.questions)
    .map((q) => q.id);
}
export const passed = (right: number) => right >= EXAM.pass;

/** The chance to get one question right today: a guess when unseen, higher in each box. */
function chance(q: Question, c: Card | undefined): number {
  if (!c) return 1 / q.answers.length;
  if (!c.last) return Math.min(0.4, 1 / q.answers.length); // a miss is never better than a guess
  return [0.7, 0.8, 0.9, 0.95, 0.97][c.box];
}
export interface Estimate {
  /** The score of a mock test taken now, on average. */
  score: number;
  /** The chance that it is a pass, 0 to 1. */
  pass: number;
  seen: number;
}
/** An estimate, not a promise: it assumes the real questions are like these. */
export function estimate(p: Progress): Estimate {
  const list = bank(p);
  const mean = list.reduce((s, q) => s + chance(q, p.cards[q.id]), 0) / list.length;
  const n = EXAM.questions;
  let pass = 0;
  let ways = 1; // n choose k, for k from n down to the pass mark
  for (let k = n; k >= EXAM.pass; k--) {
    pass += ways * mean ** k * (1 - mean) ** (n - k);
    ways = (ways * k) / (n - k + 1);
  }
  return { score: Math.round(mean * n), pass, seen: list.length - unseen(p).length };
}

export interface Ready {
  label: string;
  done: boolean;
  now: string;
}
const READY_SCORE = 18;
/** Three signs that the real test is safe to start. */
export function ready(p: Progress): Ready[] {
  const e = estimate(p);
  const all = bank(p).length;
  const good = [...p.mocks].reverse().findIndex((m) => m.right < READY_SCORE);
  const row = good === -1 ? p.mocks.length : good;
  return [
    { label: "Meet every question once", done: e.seen === all, now: `${e.seen} of ${all}` },
    {
      label: `Reach an estimated score of ${READY_SCORE}`,
      done: e.score >= READY_SCORE,
      now: `${e.score} of ${EXAM.questions}`,
    },
    { label: `Get ${READY_SCORE} or more in 3 mock tests in a row`, done: row >= 3, now: `${Math.min(row, 3)} of 3` },
  ];
}

/** The last day of the 30-day window that starts on `start`. */
export const lastDay = (start: string) => addDays(start, EXAM.windowDays - 1);

/** Year 2100: a later time in a progress file is a mistake and would win every merge. */
const LATEST = 4_102_444_800_000;
const num = (x: unknown): x is number => typeof x === "number" && x >= 0 && x < LATEST;
/**
 * Saved progress as read from storage: anything broken is left out. A question this version
 * does not know stays: dropping it would undo a newer version of the page on another device.
 */
export function clean(raw: unknown): Progress {
  const r = (typeof raw === "object" && raw !== null ? raw : {}) as Partial<Record<keyof Progress, unknown>>;
  const entries = (x: unknown) => (typeof x === "object" && x !== null ? Object.entries(x) : []);
  const cards: Progress["cards"] = {};
  for (const [id, c] of entries(r.cards))
    if (
      c &&
      num(c.box) &&
      GAPS[c.box] !== undefined &&
      isDay(c.due) &&
      isDay(c.first) &&
      num(c.right) &&
      num(c.wrong) &&
      num(c.t)
    )
      cards[id] = {
        box: c.box,
        due: c.due,
        right: c.right,
        wrong: c.wrong,
        last: c.last === true,
        ...(typeof c.attempt === "number" && { attempt: c.attempt }),
        ...(c.last === true &&
          typeof c.guess?.on === "boolean" &&
          num(c.guess.t) && {
            guess: { on: c.guess.on, t: c.guess.t },
          }),
        ...(num(c.round) && {
          round: c.round,
          ...(typeof c.priorMockRight === "boolean" && { priorMockRight: c.priorMockRight }),
          ...(num(c.reviewSteps) && Number.isInteger(c.reviewSteps) && { reviewSteps: c.reviewSteps }),
          ...(num(c.practiceOnly?.box) &&
            GAPS[c.practiceOnly.box] !== undefined &&
            isDay(c.practiceOnly.first) &&
            num(c.practiceOnly.t) && {
              practiceOnly: {
                box: c.practiceOnly.box,
                first: c.practiceOnly.first,
                t: c.practiceOnly.t,
                guessed: c.practiceOnly.guessed === true,
              },
            }),
        }),
        first: c.first,
        t: c.t,
      };
  const ticks: Progress["ticks"] = {};
  for (const [id, x] of entries(r.ticks)) if (x && num(x.t)) ticks[id] = { on: x.on === true, t: x.t };
  const mocks = (Array.isArray(r.mocks) ? r.mocks : [])
    .filter((m) => m && num(m.at) && num(m.right) && num(m.of))
    .map((m: Mock) => ({
      at: m.at,
      right: m.right,
      of: m.of,
      ...(num(m.round) && num(m.revision) && { round: m.round, revision: m.revision }),
    }));
  const pl = r.plan as Plan | null | undefined;
  const plan =
    pl && isDay(pl.start) && isDay(pl.test) && num(pl.t) ? { start: pl.start, test: pl.test, t: pl.t } : null;
  const at = r.place as Progress["place"] | undefined;
  const place = at && isPlace(at.id) && num(at.t) ? { id: at.id, t: at.t } : null;
  return { v: 1, cards, mocks, plan, ticks, place };
}

/** Remove one old mock contribution while keeping later practice. */
function dropGrade(cards: Progress["cards"], id: string) {
  const { priorMockRight, round: _round, reviewSteps: _steps, practiceOnly, ...practice } = cards[id];
  if (priorMockRight === undefined) {
    delete cards[id];
    return;
  }
  if (priorMockRight) practice.right--;
  else practice.wrong--;
  // Older copies lack a separate schedule. One remaining answer is enough to rebuild it.
  const schedule =
    practiceOnly ?? (practice.right + practice.wrong === 1 ? grade(undefined, practice.last, practice.t) : null);
  if (schedule) {
    practice.first = schedule.first;
    practice.box = schedule.box;
    practice.due = addDays(localDay(practice.t), GAPS[schedule.box]);
  }
  cards[id] = practice;
}

/** A newer open round still owns this grade. Keep other rounds and later practice. */
export function withoutMock(p: Progress, round: number): Progress {
  const cards = { ...p.cards };
  for (const [id, card] of Object.entries(cards)) {
    if (card.round === round) dropGrade(cards, id);
  }
  return { ...p, cards, mocks: p.mocks.filter((m) => m.round !== round) };
}

/** Two devices' progress as one: the newest change of each item wins, no mock is lost. */
export function merge(a: Progress, b: Progress): Progress {
  // A device left behind can time out. Keep one score and discard grades from the losing copy,
  // even if the learner has already practised those questions after finishing elsewhere.
  const key = (m: Mock) => (m.round === undefined ? `at-${m.at}` : `round-${m.round}`);
  const mocks = new Map<string, Mock>();
  const later = (a: Mock, b: Mock) => (a.revision ?? 0) - (b.revision ?? 0) || b.at - a.at;
  for (const m of [...a.mocks, ...b.mocks]) {
    const old = mocks.get(key(m));
    if (!old || later(m, old) > 0) mocks.set(key(m), m);
  }
  const cards = (p: Progress, other: Progress) => {
    const stale = new Set<number>();
    const tied = new Set<number>();
    for (const m of p.mocks) {
      const winner = mocks.get(key(m)) as Mock;
      if (m.round === undefined || winner === m) continue;
      if (later(winner, m) > 0 || winner.right !== m.right) stale.add(m.round);
      else tied.add(m.round);
    }
    if (!stale.size && !tied.size) return p.cards;
    const out = { ...p.cards };
    for (const [id, c] of Object.entries(out)) {
      if (c.round === undefined || (!stale.has(c.round) && !tied.has(c.round))) continue;
      // Tied scores can have different blanks. Keep credits with the winning answer list.
      const winner = other.cards[id];
      if (!winner || winner.round !== c.round) {
        dropGrade(out, id);
        continue;
      }
      const right = winner.priorMockRight ?? winner.last;
      if (tied.has(c.round) && right === (c.priorMockRight ?? c.last)) continue;
      if (c.priorMockRight === undefined) {
        delete out[id];
        continue;
      }
      const difference = Number(right) - Number(c.priorMockRight);
      // Replay the schedule from the winning grade without saving each practice date.
      let schedule = c;
      if (c.right + c.wrong === winner.right + winner.wrong + 1) schedule = grade(winner, c.last, c.t);
      else if (c.reviewSteps !== undefined && winner.priorMockRight === undefined) {
        const box = Math.min(GAPS.length - 1, winner.box + c.reviewSteps);
        schedule = { ...c, box, due: addDays(localDay(c.t), GAPS[box]) };
      }
      out[id] = {
        ...c,
        box: schedule.box,
        due: schedule.due,
        right: c.right + difference,
        wrong: c.wrong - difference,
        priorMockRight: right,
      };
    }
    return out;
  };
  const newest = <T extends { t: number; guess?: Card["guess"] }>(x: Record<string, T>, y: Record<string, T>) => {
    const out = { ...x };
    for (const [k, v] of Object.entries(y)) {
      const old = out[k];
      if (!old || v.t > old.t || (v.t === old.t && (v.guess?.t ?? -1) > (old.guess?.t ?? -1))) out[k] = v;
    }
    return out;
  };
  return {
    v: 1,
    cards: newest(cards(a, b), cards(b, a)),
    mocks: [...mocks.values()].sort((x, y) => x.at - y.at).slice(-50),
    plan: !a.plan || (b.plan && b.plan.t > a.plan.t) ? b.plan : a.plan,
    ticks: newest(a.ticks, b.ticks),
    place: !a.place || (b.place && b.place.t > a.place.t) ? b.place : a.place,
  };
}

/** Progress as text, in one fixed order: two devices with the same progress save the same text. */
export function pack(p: Progress): string {
  const sorted = <T>(x: Record<string, T>) =>
    Object.fromEntries(Object.entries(x).sort(([a], [b]) => (a < b ? -1 : 1)));
  return JSON.stringify({
    v: 1,
    cards: sorted(p.cards),
    mocks: p.mocks,
    plan: p.plan,
    ticks: sorted(p.ticks),
    place: p.place,
  });
}
