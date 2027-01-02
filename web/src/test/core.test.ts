import { expect, test } from "vitest";
import {
  addDays,
  answer,
  bank,
  clean,
  due,
  EMPTY,
  EXAM,
  estimate,
  gaps,
  lastDay,
  localDay,
  markGuess,
  merge,
  missed,
  mockTest,
  nextStudy,
  options,
  PLACES,
  type Place,
  type Progress,
  pack,
  QUESTIONS,
  question,
  ready,
  today,
  withoutMock,
} from "../exam/core";

test("sync corrected mock after two practice answers restores the schedule in either order", () => {
  const id = QUESTIONS[0].id;
  const start = new Date(2027, 0, 2, 12).getTime();
  const mock = (right: boolean) => ({
    ...answer(EMPTY, id, right, start, { round: 1 }),
    mocks: [{ round: 1, revision: right ? 2 : 1, at: start, of: 20, right: right ? 15 : 14 }],
  });
  const again = (p: Progress) => answer(answer(p, id, true, start + 1000), id, true, start + DAY);
  const win = mock(true);
  const stale = clean(JSON.parse(pack(again(mock(false)))));
  const expected = again(win).cards[id];
  expect(expected).toMatchObject({ right: 3, wrong: 0, box: 2, due: "2027-01-06" });
  for (const p of [merge(stale, win), merge(win, stale), merge(merge(stale, win), stale)]) {
    expect(p.cards[id]).toEqual(expected);
    expect(today(p, start + 2 * DAY).review).not.toContain(id);
  }
});

test("a tied blank keeps the review dates of practice alone after repeated imports", () => {
  const [a, b] = QUESTIONS;
  const start = new Date(2027, 0, 2, 12).getTime();
  const mark = { round: 1, revision: 3, at: start, of: 20, right: 15 };
  for (const prior of [EMPTY, answer(EMPTY, b.id, true, start - DAY)]) {
    const mock = (id: string): Progress => ({ ...answer(prior, id, true, start, mark), mocks: [{ ...mark }] });
    const local = mock(a.id);
    let other = mock(b.id);
    let expected = local;
    for (const day of [1, 2, 4]) {
      other = clean(JSON.parse(pack(answer(other, b.id, true, start + day * DAY))));
      expected = answer(expected, b.id, true, start + day * DAY);
      const imported = merge(merge(local, other), other);
      expect(imported.cards[b.id]).toEqual(expected.cards[b.id]);
      if (prior === EMPTY && day === 1) {
        expect(imported.cards[b.id]).toMatchObject({ box: 1, first: "2027-01-03", due: "2027-01-04" });
        expect(today(imported, start + 2 * DAY).review).toContain(b.id);
      }
    }
  }
});

test("dropping a stale mock keeps later practice on the same questions", () => {
  const [a, b] = QUESTIONS;
  const run = answer(answer(EMPTY, a.id, true, NOW, { round: 2 }), b.id, false, NOW, { round: 2 });
  const later = answer(answer(run, a.id, false, NOW + DAY), b.id, true, NOW + DAY);
  const { cards } = withoutMock(later, 2);
  expect(cards[a.id]).toMatchObject({ right: 0, wrong: 1, last: false });
  expect(cards[b.id]).toMatchObject({ right: 1, wrong: 0, last: true });
  expect(cards[a.id]).not.toHaveProperty("round");
  expect(cards[b.id]).not.toHaveProperty("priorMockRight");
});

const NOW = new Date(2028, 4, 2, 11).getTime();
const DAY = 86_400_000;
const all = (p: Progress, right: boolean, now: number) => bank(p).reduce((q, x) => answer(q, x.id, right, now), p);

test("the bank has 200 or more questions and each id is used once", () => {
  expect(QUESTIONS.length).toBeGreaterThanOrEqual(200);
  expect(new Set(QUESTIONS.map((q) => q.id)).size).toBe(QUESTIONS.length);
});

test("a mock test has 20 different questions, at most two about office holders", () => {
  for (let i = 0; i < 200; i++) {
    const ids = mockTest(EMPTY);
    expect(new Set(ids).size).toBe(EXAM.questions);
    expect(ids.filter((id) => question(id)?.topic === "office").length).toBeLessThanOrEqual(2);
  }
});

test("local office holders are only for people who live there", () => {
  const at = (id?: Place) =>
    bank({ ...EMPTY, place: id ? { id, t: 1 } : null })
      .filter((q) => q.place)
      .map((q) => q.place);
  expect(new Set(at("toronto"))).toEqual(new Set(["ontario", "toronto"]));
  for (const id of Object.keys(PLACES) as Place[])
    if (id !== "toronto") expect(new Set(at(id))).toEqual(new Set(at(id).length ? [id] : []));
  expect(at()).toEqual([]);
});

// Prince Edward Island has one: see gaps.test.ts for the line about its Premier.
test("every province and territory has two office questions, except Prince Edward Island", () => {
  const places = (Object.keys(PLACES) as Place[]).filter((id) => id !== "toronto");
  expect(places).toHaveLength(13);
  const few = places.filter((id) => QUESTIONS.filter((q) => q.place === id).length < 2);
  expect(few).toEqual(["prince-edward-island"]);
  expect(QUESTIONS.filter((q) => q.place === "prince-edward-island")).toHaveLength(1);
});

test("options shuffle every answer list, including True and False, without moving the answer key", () => {
  for (const q of QUESTIONS) {
    const original = q.answers.slice();
    expect(options(q, () => 0.999)).toEqual(original);
    const mixed = options(q, () => 0);
    expect(mixed).not.toEqual(original);
    expect(mixed.slice().sort()).toEqual(original.slice().sort());
    expect(q.answers).toEqual(original);
  }
});

test("a right answer comes back later each day; a miss comes back tomorrow", () => {
  const id = QUESTIONS[0].id;
  let p = answer(EMPTY, id, true, NOW);
  expect(p.cards[id].due).toBe("2028-05-03");
  p = answer(p, id, true, NOW + DAY);
  expect(p.cards[id].due).toBe("2028-05-06");
  p = answer(p, id, true, NOW + 4 * DAY);
  expect(p.cards[id].due).toBe("2028-05-13");
  p = answer(p, id, false, NOW + 11 * DAY);
  expect(p.cards[id].due).toBe("2028-05-14");
  expect(missed(p)).toEqual([id]);
});

test("a second right answer on the same day does not count as remembering", () => {
  const id = QUESTIONS[0].id;
  const once = answer(EMPTY, id, true, NOW);
  expect(answer(once, id, true, NOW + 1000).cards[id].box).toBe(once.cards[id].box);
  const again = answer(answer(EMPTY, id, false, NOW), id, true, NOW + 1000);
  expect(again.cards[id].due).toBe("2028-05-03");
  expect(missed(again)).toEqual([]);
});

test("a guess brings a strong card back today without changing the score, and can be undone", () => {
  const id = QUESTIONS[0].id;
  const known = answer(answer(EMPTY, id, true, NOW - DAY), id, true, NOW);
  const marked = markGuess(known, id, true, NOW + 1);
  expect(today(marked, NOW).review).toEqual([id]);
  expect(missed(marked)).toEqual([]);
  expect(marked.cards[id]).toMatchObject({ right: 2, wrong: 0, last: true });
  expect(nextStudy(marked)).not.toContain(id);
  const saved = clean(JSON.parse(pack(marked)));
  expect(today(merge(known, saved), NOW).review).toEqual([id]);
  const undone = markGuess(saved, id, false, NOW + 2);
  expect(today(merge(saved, undone), NOW + DAY).review).toEqual([]);
  const reviewed = answer(saved, id, true, NOW + 3);
  expect(today(reviewed, NOW).review).toEqual([]);
  expect(today(reviewed, NOW + DAY).review).toEqual([id]);
  expect(markGuess(answer(marked, id, false, NOW + 3), id, true, NOW + 4).cards[id].guess).toBeUndefined();
});

test("a guess gets priority in extra review once the whole bank is covered", () => {
  const id = QUESTIONS[0].id;
  const p = answer(all(EMPTY, true, NOW), id, true, NOW + 1);
  expect(nextStudy(p)).not.toContain(id);
  expect(nextStudy(markGuess(p, id, true, NOW + 2))).toContain(id);
});

test("the plan meets every question before the test, and stops at the day's goal", () => {
  let p: Progress = { ...EMPTY, plan: { start: "2028-04-25", test: "2028-05-09", t: 1 } };
  let now = NOW;
  for (; localDay(now) < "2028-05-09"; now += DAY) {
    const w = today(p, now);
    for (const id of w.fresh) p = answer(p, id, true, now);
    expect(today(p, now).fresh).toEqual([]);
  }
  expect(estimate(p).seen).toBe(bank(p).length);
});

test("a missed new question still counts toward today's new ones", () => {
  const w = today(EMPTY, NOW);
  let p = answer(EMPTY, w.fresh[0], false, NOW);
  p = answer(p, w.fresh[0], true, NOW + 1000);
  expect(today(p, NOW + 2000)).toMatchObject({ met: 1, goal: w.goal });
});

test("keep studying covers every eligible question in one day without repeating a batch", () => {
  for (const place of [null, ...(Object.keys(PLACES) as Place[])]) {
    let p: Progress = { ...EMPTY, place: place && { id: place, t: NOW } };
    const remaining = new Set(bank(p).map((q) => q.id));
    const first = today(p, NOW);
    for (const id of first.fresh) {
      remaining.delete(id);
      p = answer(p, id, true, NOW);
    }
    expect(today(p, NOW).fresh).toEqual([]);
    while (remaining.size) {
      const ids = nextStudy(p);
      expect(ids).toHaveLength(Math.min(20, remaining.size));
      for (const id of ids) {
        expect(remaining.delete(id), id).toBe(true);
        p = answer(p, id, true, NOW);
      }
    }
    expect(today(p, NOW)).toMatchObject({ review: [], fresh: [], goal: first.goal });
    expect(p.mocks).toHaveLength(0);
  }
});

test("keep studying after coverage revisits misses and rotates through older answers", () => {
  let p = all(EMPTY, true, NOW);
  const ids = bank(p).map((q) => q.id);
  const missedId = ids[ids.length - 1];
  p = answer(p, missedId, false, NOW + 1);
  const first = nextStudy(p);
  expect(first).toContain(missedId);
  expect(new Set(first).size).toBe(20);
  for (const id of first) p = answer(p, id, true, NOW + 2);
  const second = nextStudy(p);
  expect(second).toHaveLength(20);
  expect(second.some((id) => first.includes(id))).toBe(false);
  expect(p.cards[missedId].box).toBe(0);
});

test("keep studying makes room for older answers even with many weak ones", () => {
  let p = all(EMPTY, true, NOW);
  for (const { id } of bank(p).slice(0, 40)) {
    p = answer(p, id, false, NOW + 1);
    p = answer(p, id, true, NOW + 2);
  }
  const round = nextStudy(p);
  expect(round.filter((id) => p.cards[id].box === 0)).toHaveLength(10);
  expect(round.filter((id) => p.cards[id].box === 1)).toHaveLength(10);
});

test("due questions come weakest first", () => {
  const [a, b] = QUESTIONS;
  let p = answer(EMPTY, a.id, true, NOW);
  p = answer(p, a.id, true, NOW + DAY);
  p = answer(p, b.id, false, NOW + DAY);
  expect(due(p, "2028-05-06")).toEqual([b.id, a.id]);
});

test("today shuffles tied reviews but keeps misses and guesses ahead of stronger cards", () => {
  const [a, b, c, d] = bank(EMPTY);
  let p = answer(EMPTY, a.id, false, NOW);
  p = answer(p, b.id, true, NOW);
  p = answer(p, c.id, true, NOW, { guessed: true });
  p = answer(p, d.id, true, NOW);
  expect(today(p, NOW + DAY, () => 0.999).review).toEqual([a.id, c.id, b.id, d.id]);
  expect(today(p, NOW + DAY, () => 0.25).review).toEqual([c.id, a.id, d.id, b.id]);
});

test("the estimate starts at guessing and grows; ready needs all three signs", () => {
  const e = estimate(EMPTY);
  expect(e.score).toBeLessThan(8);
  expect(e.pass).toBeLessThan(0.01);
  let p = EMPTY;
  for (const d of [0, 1, 4, 11]) p = all(p, true, NOW + d * DAY);
  expect(estimate(p).score).toBeGreaterThanOrEqual(18);
  expect(estimate(p).pass).toBeGreaterThan(0.99);
  expect(ready(p).map((s) => s.done)).toEqual([true, true, false]);
  const mocks = [20, 12, 18, 19, 18].map((right, at) => ({ at, right, of: 20 }));
  expect(ready({ ...p, mocks }).every((s) => s.done)).toBe(true);
  expect(ready({ ...p, mocks: mocks.slice(0, 4) }).every((s) => s.done)).toBe(false);
  expect(estimate(all(EMPTY, false, NOW)).pass).toBeLessThan(0.05);
});

test("the window is 30 days with the start day counted, across a clock change", () => {
  expect(lastDay("2028-04-25")).toBe("2028-05-24");
  expect(addDays("2027-03-13", 2)).toBe("2027-03-15");
});

test("broken saved progress is dropped, good parts stay", () => {
  const id = QUESTIONS[0].id;
  const good = answer(EMPTY, id, true, NOW);
  expect(clean(JSON.parse(pack(good)))).toEqual(good);
  for (const bad of [null, 7, "x", [], { cards: 4, mocks: "no", plan: { start: "soon" }, ticks: [null] }])
    expect(clean(bad)).toEqual(EMPTY);
  const mixed = {
    ...good,
    cards: { ...good.cards, [QUESTIONS[1].id]: { box: 99 } },
    mocks: [null],
  };
  expect(clean(mixed)).toEqual(good);
});

test("a question this version does not know is kept, so an old tab never undoes a new one", () => {
  const id = QUESTIONS[0].id;
  const p = answer(EMPTY, id, true, NOW);
  const newer: Progress = { ...p, cards: { ...p.cards, "from-a-newer-version": p.cards[id] } };
  expect(clean(JSON.parse(pack(newer)))).toEqual(newer);
  expect(estimate(newer).seen).toBe(1);
});

test("a late start gets a day it can finish, and a past test date starts a new spread", () => {
  const on = (day: string) => today({ ...EMPTY, plan: { start: "2028-04-25", test: day, t: 1 } }, NOW);
  for (const day of ["2028-05-01", "2028-05-02", "2028-05-03", "2028-05-04"]) {
    expect(on(day).fresh.length).toBeGreaterThan(0);
    expect(on(day).fresh.length).toBeLessThanOrEqual(60);
  }
  expect(on("2028-05-01").goal).toBe(today(EMPTY, NOW).goal);
});

test("a miss never raises the estimate above a guess", () => {
  expect(estimate(all(EMPTY, false, NOW)).score).toBeLessThanOrEqual(estimate(EMPTY).score);
});

test("two devices merge to the same text, and the newest change wins", () => {
  const [a, b] = QUESTIONS;
  const phone = { ...answer(answer(EMPTY, a.id, false, NOW), b.id, true, NOW), mocks: [{ at: 1, right: 16, of: 20 }] };
  const mac = {
    ...answer(answer(EMPTY, b.id, false, NOW + 5), a.id, true, NOW - 5),
    mocks: [{ at: 2, right: 12, of: 20 }],
  };
  const m = merge(phone, mac);
  expect(pack(m)).toBe(pack(merge(mac, phone)));
  expect([m.cards[a.id].last, m.cards[b.id].last, m.mocks.length]).toEqual([false, false, 2]);
});

test("a time after the year 2100 in a progress file is dropped, so it cannot win a merge", () => {
  const p = clean({
    v: 1,
    ticks: { far: { on: true, t: 9e15 }, good: { on: true, t: NOW } },
    mocks: [{ at: 9e15, right: 1, of: 2 }],
  });
  expect(Object.keys(p.ticks)).toEqual(["good"]);
  expect(p.mocks).toEqual([]);
});

test("a local question met before a move does not shrink today's new questions", () => {
  const local = bank({ ...EMPTY, place: { id: "toronto", t: 1 } }).find((q) => q.place);
  if (!local) throw new Error("no local question");
  const moved = { ...answer(EMPTY, local.id, true, NOW), place: { id: "yukon" as const, t: 2 } };
  expect(today(moved, NOW).met).toBe(0);
});

test("a removed or added question changes the missing-office line by itself", () => {
  const without = QUESTIONS.filter((q) => q.id !== "premier-alberta");
  expect(gaps("alberta").map((g) => g.office)).toEqual([]);
  expect(gaps("alberta", without).map((g) => g.office)).toEqual(["premier"]);
  const added = [...QUESTIONS, { ...QUESTIONS[0], id: "leader-opposition-manitoba", place: "manitoba" }];
  expect(gaps("manitoba").map((g) => g.office)).toContain("opposition");
  expect(gaps("manitoba", added).map((g) => g.office)).not.toContain("opposition");
  expect(gaps("quebec")).toEqual([]);
  for (const id of Object.keys(PLACES) as Place[])
    for (const g of gaps(id, [])) {
      expect(g.why.length, `${id} ${g.office}`).toBeGreaterThan(12);
      expect(g.href, `${id} ${g.office}`).toMatch(/^https:/);
    }
});
