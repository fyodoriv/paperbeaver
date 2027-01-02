import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { App } from "../App";
import {
  answer,
  bank,
  EMPTY,
  EXAM,
  PLACES,
  type Place,
  type Progress,
  pack,
  QUESTIONS,
  type Question,
} from "../exam/core";
import type { Run } from "../exam/Session";
import { ACTIONS, GUIDES } from "../paperwork/Paperwork";

const NOW = new Date(2028, 4, 2, 11).getTime();
let time = NOW;
const now = () => time;
const control = (name: string | RegExp) => screen.queryByRole("link", { name }) ?? screen.getByRole("button", { name });
const click = (name: string | RegExp) => fireEvent.click(control(name));
/** The tests' own clock. It times each event and the page, so real time plays no part. */
let clock = 0;
/** How long the busy page is behind: an event's time is when the finger touched, not when the page got it. */
let lag = 0;
/** An iPhone's click time, while its click is handled. */
let stamped: number | null = null;
/** Longer than a double tap: a question's buttons answer again. */
const beat = () => {
  clock += 600;
  lag = 0;
};
/** The rest of a double tap: 130 ms later, and the page is busy for 700 ms after the first tap. */
const lateTap = (name: string | RegExp) => {
  clock += 130;
  lag = 570;
  click(name);
};
/**
 * A tap as an iPhone reports it (issue #57): the touch keeps the time the finger left, and the
 * click is stamped when the page handles it.
 */
const phoneTap = (name: string | RegExp) => {
  const el = control(name);
  fireEvent.pointerDown(el);
  fireEvent.touchEnd(el);
  stamped = clock + lag;
  fireEvent.click(el, { detail: 1 });
  stamped = null;
};
const asked = () => {
  const q = QUESTIONS.find((x) => x.q === screen.getByRole("heading", { level: 2 }).textContent);
  if (!q) throw new Error("no question on the page");
  return q;
};
const right = () => asked().answers;
const choose = (text: string) =>
  fireEvent.click(screen.queryByRole("radio", { name: text }) ?? screen.getByRole("button", { name: text }));

/** Each card holds its question and reason, in order. A right one shows its answer once. */
const explains = (cards: Element[], questions: Question[], got = true) => {
  expect(cards).toHaveLength(questions.length);
  cards.forEach((card, i) => {
    const q = questions[i];
    expect(card.querySelector("h3")?.textContent).toBe(q.q);
    expect(card.textContent).toContain(q.why);
    if (q.quote) expect(card.textContent).toContain(q.quote);
    expect(card.querySelector("a")?.href).toContain(q.quote ? `/${q.chapter}.html` : (q.source ?? "missing"));
    expect(card.querySelector("p.good")?.textContent).toBe(`Right answer: ${q.answers[0]}`);
    if (got) expect(card.textContent).not.toContain("Your answer");
    else expect(card.querySelector("p.bad")?.textContent).toBe(`Your answer: ${q.answers[1]}`);
  });
};
const headings = () => screen.queryAllByRole("heading", { name: /^Review what/ }).map((h) => h.textContent);

beforeEach(() => {
  time = NOW;
  clock = 1000;
  lag = 0;
  vi.spyOn(performance, "now").mockImplementation(() => clock + lag);
  vi.spyOn(Event.prototype, "timeStamp", "get").mockImplementation(function (this: Event) {
    return this.type === "click" ? (stamped ?? clock) : clock;
  });
  localStorage.clear();
  history.replaceState(null, "", "#today");
  window.scrollTo = vi.fn(async () => {}) as never; // Chrome returns a promise
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

test("About explains public sources and test rules without changing a mock", () => {
  render(<App now={now} />);
  const openAbout = () => {
    const label = screen.getByText("About paperbeaver");
    fireEvent.click(label);
    const details = label.closest("details");
    expect(details?.open).toBe(true);
    return details as HTMLDetailsElement;
  };
  const about = openAbout();
  const text = about.textContent ?? "";
  for (const phrase of [
    "independent",
    "public",
    "copy or reconstruct",
    "feedback from real test sessions",
    "confidential",
    "study materials",
    "Copyright Act",
    "official symbols",
    "endorse",
  ])
    expect(text.toLowerCase()).toContain(phrase.toLowerCase());
  const links = Array.from(about.querySelectorAll("a"), (a) => new URL(a.href));
  for (const suffix of [
    "/test/study.html",
    "/test/online.html",
    "/read-online.html",
    "/read-online/notice.html",
    "/transparency/terms.html",
    "/C-42/section-3.html",
    "/C-42/section-27.html",
  ]) {
    expect(links.some((link) => link.pathname.endsWith(suffix))).toBe(true);
  }
  expect(
    links.every((link) => ["https://www.canada.ca", "https://laws-lois.justice.gc.ca"].includes(link.origin)),
  ).toBe(true);
  click("Take a mock test");
  choose(right()[0]);
  const saved = localStorage.getItem("paperbeaver-run");
  expect(openAbout().textContent).toBe(text);
  fireEvent.click(screen.getByText("About paperbeaver"));
  expect(localStorage.getItem("paperbeaver-run")).toBe(saved);
  expect(screen.getByRole("radio", { checked: true })).toBeTruthy();
});

test("an unofficial round stays labelled in practice and in the results", () => {
  render(<App now={now} />);
  click("Practice");
  click(/The economy/);
  expect(screen.getByText(/Not an official test/)).toBeTruthy();
  expect(screen.queryByRole("button", { name: "Flag for review" })).toBeNull();
  while (screen.queryByRole("button", { name: "Next" })) {
    choose(right()[0]);
    click("Next");
  }
  choose(right()[0]);
  click("Finish");
  expect(screen.getByText(/Not an official test/)).toBeTruthy();
});

test("a mock lets me flag a blank, jump back and change an answer without hints or losing the clock", () => {
  render(<App now={now} />);
  click("Take a mock test");
  expect(screen.getByText(/Not an official test/)).toBeTruthy();
  const first = asked();
  click("Flag for review");
  click("Skip");
  choose(right()[1]);
  click("I guessed");
  const second = asked();
  click("Question 1, unanswered, flagged");
  expect(asked()).toBe(first);
  expect(screen.getByRole("button", { name: "Flag for review", pressed: true })).toBeTruthy();
  fireEvent.keyDown(window, { key: "2" });
  expect(document.activeElement).toBe(screen.getByRole("radio", { checked: true }));
  expect(screen.getByRole("button", { name: "Question 1, answered, flagged" })).toBeTruthy();
  expect(page()).not.toContain(first.why);
  click("Flag for review");
  time += 60_000;
  click("Question 2, answered");
  expect(asked()).toBe(second);
  expect(screen.getByRole("button", { name: "I guessed", pressed: true })).toBeTruthy();
  expect(screen.getByRole("timer").textContent).toBe("44:00 left");
  choose(second.answers[0]);
  click("Question 20, unanswered");
  click("Finish");
  expect(page()).toContain("18 questions have no answer");
  expect(page()).not.toContain(second.why);
  expect(page()).not.toContain("Right answer");
  expect(localStorage.getItem("paperbeaver-progress")).toBeNull();
  beat();
  click("Keep going");
  click("Question 2, answered");
  expect(screen.getByRole("radio", { name: second.answers[0], checked: true })).toBeTruthy();
});

test("a full mock test: no hints during it, pass mark and review after it", () => {
  render(<App now={now} />);
  click("Take a mock test");
  const seen: Question[] = [];
  for (let i = 0; i < EXAM.questions; i++) {
    const q = asked();
    seen.push(q);
    choose(q.answers[i < 15 ? 0 : 1]);
    if (i === 0 || i === 15) {
      click("I guessed");
      expect(control("I guessed").getAttribute("aria-pressed")).toBe("true");
      expect(localStorage.getItem("paperbeaver-progress")).toBeNull();
    }
    expect(screen.queryByText("Right answer")).toBeNull();
    expect(screen.queryByText(q.why)).toBeNull();
    expect(headings()).toEqual([]);
    click(i === EXAM.questions - 1 ? "Finish" : "Next");
  }
  beat();
  click("Finish and see the score");
  expect(screen.getByRole("heading", { name: "You passed this mock test" })).toBeTruthy();
  expect(screen.getByText(/Not an official test/)).toBeTruthy();
  expect(screen.getByText("15 of 20")).toBeTruthy();
  expect(screen.getAllByText(/^Your answer:/)).toHaveLength(5);
  expect(headings()).toEqual(["Review what you missed (5)", "Review what you got right (15)"]);
  const cards = screen.getAllByRole("article");
  const flags = screen.getAllByRole("button", { name: "I guessed" });
  expect(flags).toHaveLength(15);
  expect(flags[0].getAttribute("aria-pressed")).toBe("true");
  fireEvent.click(flags[1]);
  explains(cards.slice(0, 5), seen.slice(15), false);
  explains(cards.slice(5), seen.slice(0, 15));
  click("Back to today");
  expect(screen.getByText("15 of 20, pass")).toBeTruthy();
  expect(page()).toContain("2 questions to review");
  expect(screen.getByRole("button", { name: "Repeat 5 missed questions" })).toBeTruthy();
});

test("a double tap on Finish only asks: the second tap presses nothing", () => {
  render(<App now={now} />);
  click("Take a mock test");
  for (let i = 1; i < EXAM.questions; i++) click("Skip");
  click("Finish");
  click("Finish and see the score");
  click("Stop without a score");
  expect(screen.getByRole("alertdialog").textContent).toContain("A blank answer is a wrong answer");
  beat();
  click("Finish and see the score");
  expect(screen.getByText("0 of 20")).toBeTruthy();
});

test("a double tap on a new round only asks: the second tap does not close the question", () => {
  const practice = () =>
    act(() => {
      history.replaceState(null, "", "#practice");
      window.dispatchEvent(new PopStateEvent("popstate"));
    });
  render(<App now={now} />);
  practice();
  click(/Canada’s history/);
  choose(right()[0]);
  practice();
  click(/Who holds office now/);
  click("Keep it open");
  expect(screen.getByRole("alertdialog")).toBeTruthy();
  beat();
  click("Keep it open");
  expect(screen.queryByRole("alertdialog")).toBeNull();
});

test("a busy page: the second tap on Finish or Stop the test still presses nothing", () => {
  render(<App now={now} />);
  click("Take a mock test");
  click("Stop the test");
  lateTap("Stop without a score");
  lateTap("Keep going");
  expect(screen.getByRole("alertdialog")).toBeTruthy();
  beat();
  click("Keep going");
  for (let i = 1; i < EXAM.questions; i++) click("Skip");
  click("Finish");
  lateTap("Finish and see the score");
  expect(screen.getByRole("alertdialog")).toBeTruthy();
  // A slow, deliberate press works.
  clock += 700;
  click("Finish and see the score");
  expect(screen.getByText("0 of 20")).toBeTruthy();
});

test("a busy iPhone: the second tap presses nothing, and a press 0.65 s later works", () => {
  render(<App now={now} />);
  click("Take a mock test");
  for (let i = 1; i < EXAM.questions; i++) click("Skip");
  const box = () => screen.queryByRole("alertdialog")?.textContent ?? "";
  /** A tap on Finish, then one 130 ms later that the page handles 700 ms after the first. */
  const doubleTap = (name: string) => {
    beat();
    phoneTap("Finish");
    clock += 130;
    lag = 570;
    phoneTap(name);
    expect(box()).toContain("A blank answer is a wrong answer");
    // 0.65 s after the box appeared.
    clock += 520;
    lag = 0;
    phoneTap(name);
  };
  doubleTap("Keep going");
  expect(box()).toBe("");
  doubleTap("Stop without a score");
  expect(box()).toContain("Stop this test?");
  beat();
  phoneTap("Keep going");
  doubleTap("Finish and see the score");
  expect(screen.getByText("0 of 20")).toBeTruthy();
});

test("a key press after a finger's scroll keeps its own time", () => {
  render(<App now={now} />);
  click("Take a mock test");
  for (let i = 1; i < EXAM.questions; i++) click("Skip");
  // A scroll ends with a touch and no click. The key press that follows has no touch.
  fireEvent.touchEnd(document.body);
  click("Finish");
  beat();
  click("Finish and see the score");
  expect(screen.getByText("0 of 20")).toBeTruthy();
});

test("a busy page: the second tap on a topic does not answer the new round's question", () => {
  const practice = () =>
    act(() => {
      history.replaceState(null, "", "#practice");
      window.dispatchEvent(new PopStateEvent("popstate"));
    });
  render(<App now={now} />);
  practice();
  click(/Canada’s history/);
  choose(right()[0]);
  practice();
  click(/Who holds office now/);
  lateTap("Keep it open");
  lateTap("Start the new round");
  lateTap(/Canada’s history/);
  expect(screen.getByRole("alertdialog").textContent).toContain("start Who holds office now");
  clock += 700;
  click("Start the new round");
  expect(screen.getByRole("heading", { level: 1 }).textContent).toBe("Who holds office now");
});

test("stopping a mock test asks first, and keeps the test when the answer is no", () => {
  render(<App now={now} />);
  click("Take a mock test");
  click("Stop the test");
  expect(document.activeElement?.textContent).toBe("Keep going");
  beat();
  click("Keep going");
  expect(screen.getByText("Question 1 of 20")).toBeTruthy();
  click("Stop the test");
  beat();
  click("Stop without a score");
  expect(screen.getByRole("button", { name: "Take a mock test" })).toBeTruthy();
  expect(screen.queryByText("Your last mock tests")).toBeNull();
});

test("a refresh in the middle keeps the test, its answers and its clock", () => {
  render(<App now={now} />);
  click("Take a mock test");
  const first = screen.getByRole("heading", { level: 2 }).textContent;
  choose(right()[0]);
  cleanup();
  time += 60_000;
  render(<App now={now} />);
  expect(screen.getByRole("heading", { level: 2 }).textContent).toBe(first);
  expect(screen.getByRole("timer").textContent).toBe("44:00 left");
  expect(screen.getByRole("radio", { name: right()[0], checked: true })).toBeTruthy();
});

test("the timer warns at 5 minutes and ends with all twenty missed on the last question", () => {
  vi.useFakeTimers();
  render(<App now={now} />);
  click("Take a mock test");
  for (let i = 0; i < 19; i++) click("Skip");
  time += 40 * 60_000 - 1;
  act(() => void vi.advanceTimersByTime(1000));
  expect(screen.queryByText("5 minutes or less left.")).toBeNull();
  time++;
  act(() => void vi.advanceTimersByTime(1000));
  expect(screen.getByText("5 minutes or less left.")).toBeTruthy();
  time += 5 * 60_000;
  act(() => void vi.advanceTimersByTime(1000));
  expect(screen.getByText(/Time is up/)).toBeTruthy();
  expect(screen.getByText("0 of 20")).toBeTruthy();
  expect(headings()).toEqual(["Review what you missed (20)"]);
  expect(screen.getAllByRole("article")).toHaveLength(20);
});

test("practice shows the reason at once and brings a miss back at the end", () => {
  render(<App now={now} />);
  click("Practice");
  click(/The economy/);
  const missedQ = screen.getByRole("heading", { level: 2 }).textContent;
  choose(right()[1]);
  expect(screen.getByText(/Not right/)).toBeTruthy();
  expect(screen.getByText(/The guide says/)).toBeTruthy();
  expect(document.activeElement?.textContent).toBe("Next");
  while (screen.queryByRole("button", { name: "Next" })) {
    click("Next");
    if (screen.queryByRole("button", { name: "Finish" })) break;
    choose(right()[0]);
  }
  expect(screen.getByRole("heading", { level: 2 }).textContent).toBe(missedQ);
  choose(right()[0]);
  click("Finish");
  const n = QUESTIONS.filter((q) => q.topic === "economy").length;
  expect(screen.getByText(`${n - 1} of ${n}`)).toBeTruthy();
});

test("number keys pick an answer", () => {
  render(<App now={now} />);
  click("Start today’s questions");
  fireEvent.keyDown(window, { key: "1" });
  expect(document.querySelector("[aria-pressed=true]")).toBeTruthy();
});

test("the dates: the form refuses a day outside the window, then plans the days", () => {
  render(<App now={now} />);
  const test = screen.getByLabelText("Day of your first try");
  fireEvent.change(screen.getByLabelText("Start date in the invitation"), { target: { value: "2028-04-25" } });
  fireEvent.change(test, { target: { value: "2028-05-25" } });
  expect(screen.getByRole("button", { name: "Save the dates" }).hasAttribute("disabled")).toBe(true);
  fireEvent.change(test, { target: { value: "2028-05-09" } });
  click("Save the dates");
  expect(screen.getByRole("heading", { level: 1 }).textContent).toBe("Your test is in 7 days");
  expect(document.body.textContent).toContain("Your window ends Wed, May 24");
});

test("test-day ticks stay after a reload", () => {
  render(<App now={now} />);
  click("Test day");
  fireEvent.click(screen.getByLabelText("Turn off your VPN."));
  cleanup();
  location.hash = "test-day";
  render(<App now={now} />);
  expect((screen.getByLabelText("Turn off your VPN.") as HTMLInputElement).checked).toBe(true);
});

test("every guide opens, and no id or raw date is shown", () => {
  render(<App now={now} />);
  click("Paperwork");
  for (const a of ACTIONS) expect(screen.getByText(a.command)).toBeTruthy();
  for (const g of GUIDES) {
    click(new RegExp(`^${g.title.replace(/[()]/g, "\\$&")}`));
    const text = document.querySelector("main")?.textContent ?? "";
    expect(text).not.toContain(g.id);
    expect(text).not.toMatch(/\d{4}-\d{2}-\d{2}/);
    click("All paperwork");
  }
});

test("blocked storage: the app works and says that it does not save", () => {
  vi.spyOn(Storage.prototype, "setItem").mockImplementation(() => {
    throw new Error("blocked");
  });
  render(<App now={now} />);
  click("Start today’s questions");
  choose(right()[0]);
  click("Stop here");
  expect(screen.getAllByText(/does not save your progress/).length).toBeGreaterThan(0);
});

test("blocked storage: the first page says so, before anything is lost", () => {
  vi.spyOn(Storage.prototype, "setItem").mockImplementation(() => {
    throw new Error("blocked");
  });
  render(<App now={now} />);
  expect(screen.getAllByText(/does not save your progress/).length).toBeGreaterThan(0);
  expect(screen.queryByText(/saved only in this browser/)).toBeNull();
});

test("the storage check leaves nothing behind", () => {
  render(<App now={now} />);
  expect(Object.keys(localStorage)).toEqual([]);
});

test("Stop on the last question asks about stopping, and Finish asks about finishing", () => {
  render(<App now={now} />);
  click("Take a mock test");
  for (let i = 1; i < 20; i++) click("Skip");
  click("Stop the test");
  expect(screen.getByText(/^Stop this test\?/)).toBeTruthy();
  expect(screen.queryByRole("button", { name: "Finish and see the score" })).toBeNull();
  beat();
  click("Keep going");
  click("Finish");
  expect(screen.getByText(/^20 questions have no answer/)).toBeTruthy();
});

test("a running test still says that it is private", () => {
  render(<App now={now} />);
  click("Take a mock test");
  expect(screen.getByText(/your answers stay in this browser/)).toBeTruthy();
});

test("the citizenship checklist shows one way to apply, and a tick never changes the way", () => {
  location.hash = "#paperwork/ca-citizenship-adult";
  render(<App now={now} />);
  const box = (name: string) => screen.queryByRole("checkbox", { name });
  const sign = "Done: Sign in to your IRCC citizenship account";
  expect(screen.getAllByText("If you are 18 to 54").length).toBeGreaterThan(0);
  expect(screen.getAllByText("If it applies to you").length).toBeGreaterThan(0);
  expect(screen.getByText("0 of 35 steps done")).toBeTruthy();
  expect(box("Done: Mail the application")).toBeNull();
  fireEvent.click(box(sign) as HTMLElement);
  expect(screen.getByText("1 of 35 steps done")).toBeTruthy();
  fireEvent.click(box("I apply on paper, not online") as HTMLElement);
  // The online tick is kept, does not count here, and does not hide a paper step.
  expect(screen.getByText("0 of 36 steps done")).toBeTruthy();
  expect(box(sign)).toBeNull();
  expect(box("Done: Mail the application")).toBeTruthy();
  fireEvent.click(box("I apply on paper, not online") as HTMLElement);
  expect(screen.getByText("1 of 35 steps done")).toBeTruthy();
});

test("blocked storage: a mock test says at once that a reload loses it", () => {
  vi.spyOn(Storage.prototype, "setItem").mockImplementation(() => {
    throw new Error("blocked");
  });
  render(<App now={now} />);
  click("Take a mock test");
  expect(screen.getByText(/does not save your progress/)).toBeTruthy();
});

test("a progress file from another device is added, and a wrong file changes nothing", async () => {
  const [a, b] = QUESTIONS;
  localStorage.setItem("paperbeaver-progress", pack(answer(EMPTY, b.id, false, NOW)));
  render(<App now={now} />);
  const give = (text: string) =>
    fireEvent.change(screen.getByLabelText("Add a progress file"), {
      target: { files: [{ text: async () => text }] },
    });
  const cards = () => Object.keys(JSON.parse(localStorage.getItem("paperbeaver-progress") ?? "{}").cards).sort();
  for (const wrong of ["not json", "[]", '{"v":2}', "null"]) {
    give(wrong);
    await screen.findByText("This is not a paperbeaver progress file.");
    expect(cards()).toEqual([b.id]);
  }
  give(pack(answer(EMPTY, a.id, true, NOW)));
  await screen.findByText(/both devices/);
  expect(cards()).toEqual([a.id, b.id].sort());
});

test("a paperwork step stays ticked after a reload and moves the next step", () => {
  render(<App now={now} />);
  click("Paperwork");
  const g = GUIDES[0];
  const [first, second] = g.steps.flatMap((x) => x.items);
  const open = () => click(new RegExp(`^${g.title.replace(/[()]/g, "\\$&")}`));
  open();
  expect(screen.getByText(`Next: ${first.title}`)).toBeTruthy();
  fireEvent.click(screen.getByLabelText(`Done: ${first.title}`));
  cleanup();
  render(<App now={now} />); // the address still names the checklist
  expect(screen.getByText(`Next: ${second.title}`)).toBeTruthy();
});

test("the place decides which office holders are asked", () => {
  render(<App now={now} />);
  const n = () => {
    click("Practice");
    const text = screen.getByRole("button", { name: /Who holds office now/ }).textContent ?? "";
    click("Today");
    return Number(/of (\d+)/.exec(text)?.[1]);
  };
  const canada = n();
  fireEvent.click(screen.getByLabelText("Toronto"));
  expect(n()).toBe(canada + 4);
  fireEvent.click(screen.getByLabelText("Alberta"));
  expect(n()).toBe(canada + 3);
  fireEvent.click(screen.getByLabelText("Yukon"));
  expect(n()).toBe(canada + 2); // no Premier question: the gap line below says so
});

test("a blank mock answer is not studied: only answered questions change the plan", () => {
  render(<App now={now} />);
  click("Take a mock test");
  choose(right()[0]);
  time += (EXAM.minutes + 1) * 60_000; // the time runs out with 19 blank
  cleanup();
  render(<App now={now} />);
  const saved = JSON.parse(localStorage.getItem("paperbeaver-progress") ?? "{}");
  expect(Object.keys(saved.cards)).toHaveLength(1);
  expect(saved.mocks).toMatchObject([{ right: 1, of: 20 }]);
});

test("two tabs: a save in one tab keeps what the other tab saved", () => {
  render(<App now={now} />);
  const other = answer(EMPTY, QUESTIONS[0].id, true, NOW);
  localStorage.setItem("paperbeaver-progress", pack(other));
  click("Test day");
  fireEvent.click(screen.getByLabelText("Turn off your VPN."));
  const saved = JSON.parse(localStorage.getItem("paperbeaver-progress") ?? "{}");
  expect(Object.keys(saved.cards)).toEqual([QUESTIONS[0].id]);
});

test("a page left open past midnight shows the new day's work", () => {
  const seen = bank(EMPTY).reduce((p, q) => answer(p, q.id, true, NOW), EMPTY);
  localStorage.setItem("paperbeaver-progress", pack(seen));
  render(<App now={now} />);
  const before = document.body.textContent;
  time += 86_400_000;
  act(() => void window.dispatchEvent(new Event("focus")));
  expect(document.body.textContent).not.toBe(before);
  expect(document.body.textContent).toContain(`${bank(EMPTY).length} questions`);
});

test("a tick from a device with a fast clock can be undone here", () => {
  render(<App now={now} />);
  click("Test day");
  const box = () => screen.getByLabelText("Turn off your VPN.") as HTMLInputElement;
  time += 60 * 60_000;
  fireEvent.click(box());
  time -= 60 * 60_000;
  fireEvent.click(box());
  expect(box().checked).toBe(false);
});

test("delete in one tab ends the test that runs in another tab, so nothing is written back", () => {
  render(<App now={now} />);
  click("Save the dates");
  click("Take a mock test");
  choose(right()[0]);
  localStorage.clear();
  act(() => void window.dispatchEvent(new StorageEvent("storage", { key: "paperbeaver-progress", newValue: null })));
  expect(screen.getByRole("button", { name: "Take a mock test" })).toBeTruthy();
  expect(localStorage).toHaveLength(0);
});

test("the audio book: the address is copied, the steps are shown, and every chapter has a link", async () => {
  const writeText = vi.fn(async () => {});
  vi.stubGlobal("navigator", { ...navigator, clipboard: { writeText } });
  render(<App now={now} />);
  await act(async () => click("Copy the podcast address"));
  expect(writeText).toHaveBeenCalledWith("https://fyodoriv.github.io/paperbeaver/listen.xml");
  for (const device of ["iPhone", "Android", "Windows", "Mac"]) expect(screen.getByText(device)).toBeTruthy();
  expect(screen.getByText(/Library.*Follow a Show by URL/)).toBeTruthy();
  vi.unstubAllGlobals();
  const chapters = [...document.querySelectorAll<HTMLAnchorElement>(".chapters a")];
  expect(chapters).toHaveLength(14);
  expect(chapters.every((a) => a.href.startsWith("https://www.canada.ca/") && a.href.endsWith(".mp3"))).toBe(true);
});

test("delete my data: asks first, then removes all of it, also in another open tab", () => {
  render(<App now={now} />);
  click("Save the dates");
  expect(screen.getByText(/Your answers and dates are never sent anywhere\. No account/)).toBeTruthy();
  click("Delete my data");
  click("Keep it");
  expect(localStorage.getItem("paperbeaver-progress")).toBeTruthy();
  click("Delete my data");
  click("Delete everything");
  expect(localStorage).toHaveLength(0);
  expect(screen.getByRole("heading", { name: "Set your dates" })).toBeTruthy();

  // This page is now the other tab: it holds dates, and the delete happens elsewhere.
  click("Save the dates");
  localStorage.removeItem("paperbeaver-progress");
  act(() => void window.dispatchEvent(new StorageEvent("storage", { key: "paperbeaver-progress", newValue: null })));
  expect(screen.getByRole("heading", { name: "Set your dates" })).toBeTruthy();
  expect(localStorage).toHaveLength(0);
});

test("an open mock test: shown on every view, never replaced, and its score waits when the time is up", () => {
  render(<App now={now} />);
  click("Take a mock test");
  choose(right()[0]);
  act(() => {
    history.replaceState(null, "", "#practice");
    window.dispatchEvent(new PopStateEvent("popstate"));
  });
  expect(screen.getByText(/is still open, at question 1 of 20/)).toBeTruthy();
  click(/The economy/);
  expect(document.activeElement?.textContent).toBe("Continue");
  expect(JSON.parse(localStorage.getItem("paperbeaver-run") ?? "{}").mode).toBe("mock");
  time += 46 * 60_000;
  click("Continue");
  expect(screen.getByText(/Time is up/)).toBeTruthy();
  expect(screen.getByText("1 of 20")).toBeTruthy();
  expect(location.hash).toBe("#result");
});

test("a test that another tab already closed is not scored again, even before this tab hears of it", () => {
  render(<App now={now} />);
  click("Take a mock test");
  for (let i = 0; i < 19; i++) click("Skip");
  localStorage.removeItem("paperbeaver-run");
  click("Finish");
  beat();
  click("Finish and see the score");
  expect(screen.queryByText("0 of 20")).toBeNull();
  expect(screen.getByRole("button", { name: "Take a mock test" })).toBeTruthy();
  expect(screen.queryByText("Your last mock tests")).toBeNull();
});

test("a mock test whose time ran out while the app was closed offers its score, dated when it ended", () => {
  render(<App now={now} />);
  click("Take a mock test");
  cleanup();
  history.replaceState(null, "", "#today");
  time += 24 * 60 * 60_000;
  render(<App now={now} />);
  expect(screen.getByText(/The time is up/)).toBeTruthy();
  click("See the score");
  expect(screen.getByText("0 of 20")).toBeTruthy();
  const { mocks } = JSON.parse(localStorage.getItem("paperbeaver-progress") ?? "{}");
  expect(mocks).toHaveLength(1);
  expect(JSON.stringify(mocks)).toContain(String(NOW + 45 * 60_000));
});

test("a test finished in another tab closes here, so its score is counted once", () => {
  render(<App now={now} />);
  click("Take a mock test");
  localStorage.removeItem("paperbeaver-run");
  act(() => void window.dispatchEvent(new StorageEvent("storage", { key: "paperbeaver-run", newValue: null })));
  expect(screen.getByRole("button", { name: "Take a mock test" })).toBeTruthy();
  expect(screen.queryByText(/is still open/)).toBeNull();
  expect(location.hash).toBe("#today");
});

const MAIN = ["premier", "crown", "opposition"] as const;
const PREFIX = {
  premier: ["premier-"],
  crown: ["lieutenant-governor-", "commissioner-"],
  opposition: ["leader-opposition-", "party-official-opposition-"],
};
const page = () => document.body.textContent ?? "";

test("each of the 13 places says which main office its questions do not cover, with a link", () => {
  render(<App now={now} />);
  const places = (Object.keys(PLACES) as Place[]).filter((id) => id !== "toronto");
  expect(places).toHaveLength(13);
  for (const id of places) {
    fireEvent.click(screen.getByLabelText(PLACES[id]));
    const noParties = id === "northwest-territories" || id === "nunavut";
    expect(page().includes("has no parties"), `${id}: parties`).toBe(noParties);
    for (const office of MAIN) {
      const asked = QUESTIONS.some((q) => q.place === id && PREFIX[office].some((x) => q.id.startsWith(x)));
      const line = document.querySelector(`[data-gap="${office}"]`);
      const gap = !asked && !(office === "opposition" && noParties);
      expect(Boolean(line), `${id}: ${office}`).toBe(gap);
      if (line) expect(line.querySelector("a")?.href, `${id}: ${office}`).toMatch(/^https:/);
    }
  }
});

test("Prince Edward Island and Yukon show a Premier gap line with a link on both pages", () => {
  for (const id of ["prince-edward-island", "yukon"] as const)
    for (const hash of ["#today", "#test-day"]) {
      history.replaceState(null, "", hash);
      localStorage.setItem("paperbeaver-progress", pack({ ...EMPTY, place: { id, t: 1 } }));
      render(<App now={now} />);
      const line = document.querySelector('[data-gap="premier"]');
      expect(line?.textContent, `${id} ${hash}`).toContain(
        "Our check could not read an official page that names them as Premier.",
      );
      expect(line?.querySelector("a")?.href, `${id} ${hash}`).toBe(
        "https://www.legassembly.sk.ca/library/research-help/premiers-of-canada-and-leaders-of-opposition/",
      );
      cleanup();
    }
});

test("Nunavut warns on both pages that the federal list may be out of date", () => {
  for (const hash of ["#today", "#test-day"]) {
    history.replaceState(null, "", hash);
    localStorage.setItem("paperbeaver-progress", pack({ ...EMPTY, place: { id: "nunavut", t: 1 } }));
    render(<App now={now} />);
    expect(document.querySelector('[data-gap="crown"]')?.textContent, hash).toContain(
      "The federal list may still show a former Commissioner.",
    );
    cleanup();
  }
});

test("with no place chosen, Test day says to look up the four names", () => {
  history.replaceState(null, "", "#test-day");
  render(<App now={now} />);
  expect(page()).toContain("look up four names");
});

test("ready is never claimed while an office is not covered without saying so in the same block", () => {
  for (const [id, missing] of [
    [null, "office holders of your province or territory"],
    ["nunavut", "Commissioner"],
    ["british-columbia", "opposition leader"],
  ] as const) {
    const place = id ? { id, t: 1 } : null;
    let p: Progress = { ...EMPTY, place };
    // Four right answers on four days: every card reaches the top box.
    for (const d of [4, 3, 2, 1]) for (const q of bank(p)) p = answer(p, q.id, true, NOW - d * 86_400_000);
    p = { ...p, mocks: [1, 2, 3].map((n) => ({ at: NOW - n, right: 20, of: 20 })) };
    localStorage.setItem("paperbeaver-progress", pack(p));
    render(<App now={now} />);
    const block = screen.getByRole("heading", { name: /You are ready/ }).parentElement;
    expect(screen.queryByRole("heading", { name: "You are ready for the real test" }), String(id)).toBeNull();
    expect(block?.className, String(id)).toBe("readiness");
    expect(block?.textContent, String(id)).toContain(missing);
    cleanup();
  }
});

test("a perfect practice round: every answer is explained and nothing is listed as missed", () => {
  render(<App now={now} />);
  click("Practice");
  click(/The economy/);
  const seen: Question[] = [];
  do {
    if (seen.length) click("Next");
    const q = asked();
    seen.push(q);
    choose(q.answers[0]);
  } while (!screen.queryByRole("button", { name: "Finish" }));
  click("Finish");
  expect(headings()).toEqual([`Review what you got right (${seen.length})`]);
  explains(screen.getAllByRole("article"), seen);
});

test("a right retry stays a miss: only first tries are listed as right", () => {
  render(<App now={now} />);
  click("Practice");
  click(/The economy/);
  const first = asked();
  choose(first.answers[1]);
  const later: Question[] = [];
  const total = bank(EMPTY).filter((q) => q.topic === "economy").length;
  for (let i = 1; i < total; i++) {
    click("Next");
    const q = asked();
    later.push(q);
    choose(q.answers[0]);
  }
  click("Next");
  expect(asked().id).toBe(first.id);
  choose(first.answers[0]);
  click("I guessed");
  click("Finish");
  expect(screen.getByText(`${total - 1} of ${total}`)).toBeTruthy();
  expect(headings()).toEqual(["Review what you missed (1)", `Review what you got right (${later.length})`]);
  const [missed, ...got] = screen.getAllByRole("article");
  explains([missed], [first], false);
  explains(got, later);
  const retry = control("I guessed on the retry");
  expect(retry.getAttribute("aria-pressed")).toBe("true");
  fireEvent.click(retry);
  expect(retry.getAttribute("aria-pressed")).toBe("false");
  expect(screen.getByText(`${total - 1} of ${total}`)).toBeTruthy();
});

/** Today's work is done: all but `left` questions were answered today, so none is due. */
const studied = (left: number) => {
  const seen = bank(EMPTY)
    .slice(left)
    .reduce((p, q) => answer(p, q.id, true, NOW), EMPTY);
  localStorage.setItem("paperbeaver-progress", pack(seen));
};
const roundSize = () => Number(/Question 1 of (\d+)/.exec(page())?.[1]);

test("a practice guess survives reload, can be undone on the result, and returns in Today", () => {
  studied(1);
  render(<App now={now} />);
  click("Keep studying");
  const q = asked();
  choose(q.answers[0]);
  click("I guessed");
  cleanup();
  render(<App now={now} />);
  expect(control("I guessed").getAttribute("aria-pressed")).toBe("true");
  click("Finish");
  expect(screen.getByText("1 of 1")).toBeTruthy();
  expect(control("I guessed").getAttribute("aria-pressed")).toBe("true");
  click("I guessed");
  expect(control("I guessed").getAttribute("aria-pressed")).toBe("false");
  click("I guessed");
  click("Back to today");
  click("Start today’s questions");
  expect(asked()).toBe(q);
  choose(q.answers[0]);
  expect(control("I guessed").getAttribute("aria-pressed")).toBe("false");
  click("Finish");
  click("Back to today");
  expect(page()).toContain("Today’s questions are done");
});

test.each([
  [0, true],
  [1000, true],
  [0, false],
] as const)("a saved result cannot edit another tab’s answer (delay %i, notified %s)", (delay, notified) => {
  studied(1);
  render(<App now={now} />);
  click("Keep studying");
  const q = asked();
  choose(q.answers[0]);
  click("Finish");
  expect(control("I guessed")).toBeTruthy();
  const key = "paperbeaver-progress";
  const other = answer(EMPTY, q.id, true, NOW + delay, { attempt: 0.25 });
  other.cards[q.id].guess = { on: true, t: NOW + 2000 };
  const newValue = pack(other);
  localStorage.setItem(key, newValue);
  if (notified) act(() => void window.dispatchEvent(new StorageEvent("storage", { key, newValue })));
  else {
    time += 3000;
    click("I guessed");
    expect(JSON.parse(localStorage.getItem(key) ?? "{}").cards[q.id]).toEqual(other.cards[q.id]);
  }
  expect(screen.queryByRole("button", { name: "I guessed" })).toBeNull();
});

test("changing a mock answer clears its guess and stopping discards it", () => {
  render(<App now={now} />);
  click("Take a mock test");
  choose(right()[1]);
  click("I guessed");
  choose(right()[0]);
  expect(control("I guessed").getAttribute("aria-pressed")).toBe("false");
  click("I guessed");
  click("Stop the test");
  beat();
  click("Stop without a score");
  expect(localStorage.getItem("paperbeaver-progress")).toBeNull();
});

test("new questions only skips due cards without clearing the daily review", () => {
  studied(2);
  time += 86_400_000;
  render(<App now={now} />);
  expect(screen.getByRole("button", { name: "Start today’s questions" })).toBeTruthy();
  click("New questions only");
  expect(roundSize()).toBe(2);
  const fresh = bank(EMPTY).slice(0, 2);
  expect(fresh).toContain(asked());
  choose(right()[0]);
  click("Next");
  expect(fresh).toContain(asked());
  choose(right()[0]);
  click("Finish");
  click("Back to today");
  expect(page()).toContain(`${bank(EMPTY).length - 2} questions to review`);
});

test("Keep studying uses the current place even with a saved round for another place", () => {
  studied(0);
  render(<App now={now} />);
  fireEvent.click(screen.getByLabelText("Alberta"));
  click("Keep studying");
  expect(asked().place).toBe("alberta");
  choose(right()[0]);
  cleanup();
  history.replaceState(null, "", "#today");
  render(<App now={now} />);
  click("Keep studying");
  expect(screen.getByRole("alertdialog")).toBeTruthy();
  fireEvent.click(screen.getByLabelText("Yukon"));
  expect(screen.queryByRole("alertdialog")).toBeNull();
  click("Keep studying");
  beat();
  click("Start the new round");
  expect(asked().place).toBe("yukon");
});

test("after today's work, Keep studying starts 20 more and shows how many are new", () => {
  studied(25);
  render(<App now={now} />);
  expect(screen.getByRole("heading", { name: "Today’s questions are done" })).toBeTruthy();
  expect(page()).toContain("25 new questions left");
  expect(page()).toContain("Try 20 more");
  click("Keep studying");
  expect(screen.getByRole("heading", { level: 1 }).textContent).toBe("Keep studying");
  expect(roundSize()).toBe(20);
});

test("the last new questions make a short round, and its result goes on to review", () => {
  studied(2);
  render(<App now={now} />);
  click("Keep studying");
  expect(roundSize()).toBe(2);
  choose(right()[0]);
  click("Next");
  choose(right()[0]);
  click("Finish");
  expect(page()).toContain("You’ve answered every question");
  click("Keep studying");
  expect(roundSize()).toBe(20);
});

test("a mock result counts its answers as seen and offers Keep studying", () => {
  render(<App now={now} />);
  click("Take a mock test");
  for (let i = 0; i < EXAM.questions; i++) {
    choose(right()[0]);
    click(i === EXAM.questions - 1 ? "Finish" : "Next");
  }
  beat();
  click("Finish and see the score");
  expect(page()).toContain(`${bank(EMPTY).length - EXAM.questions} new questions left`);
  expect(screen.getByRole("button", { name: "Take another mock test" })).toBeTruthy();
  expect(screen.getByRole("button", { name: "Back to today" })).toBeTruthy();
  click("Keep studying");
  expect(screen.getByRole("heading", { level: 1 }).textContent).toBe("Keep studying");
});

test("a page frozen before the first finger lifts: the second tap presses nothing", () => {
  render(<App now={now} />);
  click("Take a mock test");
  for (let i = 1; i < EXAM.questions; i++) click("Skip");
  const finish = control("Finish");
  // The page gets both touches first, then both clicks.
  for (let i = 0; i < 2; i++) {
    clock += 80;
    fireEvent.pointerDown(finish);
    clock += 40;
    fireEvent.touchEnd(finish);
  }
  stamped = clock + 700;
  fireEvent.click(finish, { detail: 1 });
  stamped += 15;
  fireEvent.click(control("Finish and see the score"), { detail: 1 });
  stamped = null;
  expect(screen.getByRole("alertdialog")).toBeTruthy();
});

test("a busy iPhone: the second tap on a topic does not answer the new round's question", () => {
  const practice = () =>
    act(() => {
      history.replaceState(null, "", "#practice");
      window.dispatchEvent(new PopStateEvent("popstate"));
    });
  render(<App now={now} />);
  practice();
  click(/Canada’s history/);
  choose(right()[0]);
  practice();
  phoneTap(/Who holds office now/);
  clock += 130;
  lag = 570;
  phoneTap("Keep it open");
  phoneTap("Start the new round");
  phoneTap(/Canada’s history/);
  expect(screen.getByRole("alertdialog").textContent).toContain("start Who holds office now");
  clock += 700;
  lag = 0;
  phoneTap("Start the new round");
  expect(screen.getByRole("heading", { level: 1 }).textContent).toBe("Who holds office now");
});

test("a key press after a scroll in the open box keeps its own time", () => {
  render(<App now={now} />);
  click("Take a mock test");
  for (let i = 1; i < EXAM.questions; i++) click("Skip");
  click("Finish");
  fireEvent.touchEnd(document.body);
  beat();
  click("Finish and see the score");
  expect(screen.getByText("0 of 20")).toBeTruthy();
});

/** Each switch starts a fresh browser. Only the copied text travels between them. */
function devices() {
  let text = "";
  vi.stubGlobal("navigator", {
    ...navigator,
    clipboard: {
      writeText: async (s: string) => {
        text = s;
      },
      readText: async () => text,
    },
  });
  const open = (storage: Record<string, string> = {}) => {
    cleanup();
    localStorage.clear();
    for (const [k, v] of Object.entries(storage)) localStorage.setItem(k, v);
    history.replaceState(null, "", "#today");
    render(<App now={now} />);
  };
  const sync = async (name: string) => {
    const summary = screen.getByText("Sync devices").closest("details");
    if (!summary?.open) fireEvent.click(screen.getByText("Sync devices"));
    await act(async () => {
      click(name);
    });
  };
  open();
  return {
    open,
    copy: async () => {
      await sync("Copy session");
      return text;
    },
    paste: async (s = text) => {
      text = s;
      await sync("Paste session");
    },
    round: () => JSON.parse(localStorage.getItem("paperbeaver-run") ?? "null"),
    history: () => JSON.parse(localStorage.getItem("paperbeaver-progress") ?? "null"),
  };
}

/** Save a mock at the pass boundary. Question 15 decides the verdict. */
function boundaryMock(passing: boolean) {
  const d = devices();
  click("Take a mock test");
  const run: Run = d.round();
  run.at = 14;
  for (const [i, item] of run.items.slice(0, 15).entries()) {
    const q = QUESTIONS.find((x) => x.id === item.id) as Question;
    item.pick = q.answers[i < 14 || passing ? 0 : 1];
  }
  d.open({ "paperbeaver-run": JSON.stringify(run) });
  click("Continue");
  return { d, run };
}

test.each(["click", "digit"])("deadline rejects late answers by %s at the pass boundary", (input) => {
  for (const passing of [true, false]) {
    for (const offset of [-1, 0, 100]) {
      const { d, run } = boundaryMock(passing);
      const answer = right()[passing ? 1 : 0];
      time = run.ends + offset;
      if (input === "click") choose(answer);
      else fireEvent.keyDown(window, { key: String(run.items[14].options.indexOf(answer) + 1) });
      if (offset < 0) {
        expect(d.round().items[14].pick).toBe(answer);
        time = run.ends;
        d.open({ ...localStorage });
        click("See the score");
      }
      const pass = offset < 0 ? !passing : passing;
      expect(location.hash).toBe("#result");
      expect(screen.getByText(/Time is up/)).toBeTruthy();
      expect(screen.getByRole("heading", { name: pass ? "You passed this mock test" : "Not a pass yet" })).toBeTruthy();
      expect(d.history().mocks).toMatchObject([{ right: pass ? 15 : 14, at: run.ends }]);
      expect(d.round().done.items[14].pick).toBe(offset < 0 ? answer : run.items[14].pick);
    }
  }
});

test.each(["Stop the test", "Finish"])("expiry wins over confirmation of %s", (action) => {
  const { d, run } = boundaryMock(true);
  if (action === "Finish") click("Question 20, unanswered");
  click(action);
  beat();
  time = run.ends + 10;
  click(action === "Finish" ? "Finish and see the score" : "Stop without a score");
  expect(location.hash).toBe("#result");
  expect(screen.getByText(/Time is up/)).toBeTruthy();
  expect(d.history().mocks).toMatchObject([{ right: 15, at: run.ends }]);
  expect(d.round().done.items).toEqual(run.items);
});

test.each(["Stop the test", "Finish"])("cancelling the confirmation restores focus after %s", (action) => {
  const { d } = boundaryMock(true);
  if (action === "Finish") click("Question 20, unanswered");
  click(action);
  beat();
  click("Keep going");
  expect(document.activeElement).toBe(screen.getByRole("heading", { level: 2 }));
  expect(d.round().at).toBe(action === "Finish" ? 19 : 14);
});

test("shortcut preserves intended selection after Next, Back and on Sync controls", async () => {
  const { d, run } = boundaryMock(true);
  click("I guessed");
  const first = d.round().items[14];
  click("Next");
  fireEvent.keyDown(window, { key: "1", repeat: true });
  expect(d.round().items[15].pick).toBeNull();
  click("Back");
  const key = String(run.items[14].options.indexOf(right()[1]) + 1);
  fireEvent.keyDown(window, { key, repeat: true });
  expect(d.round().items[14]).toEqual(first);
  await d.copy();
  control("Copy session").focus();
  fireEvent.keyDown(document.activeElement as Element, { key });
  expect(d.round().items[14]).toEqual(first);
});

test("shortcut preserves intended selection and retry count in practice", async () => {
  const d = devices();
  click("Start today’s questions");
  choose(right()[0]);
  click("Next");
  const before = d.round();
  const key = String(before.items[1].options.indexOf(right()[1]) + 1);
  fireEvent.keyDown(window, { key, repeat: true });
  await d.copy();
  fireEvent.keyDown(control("Copy session"), { key });
  expect(d.round()).toEqual(before);
});

test.each(["active", "finished"])("sync stale copy before local timeout review (%s)", async (kind) => {
  const { d, run } = boundaryMock(false);
  const original = { ...localStorage };
  let stale = await d.copy();
  choose(right()[0]);
  const current = { ...localStorage };
  time = run.ends;
  if (kind === "finished") {
    d.open(original);
    click("See the score");
    stale = await d.copy();
  }
  d.open(current);
  const extra = QUESTIONS.find((q) => !run.items.some((item) => item.id === q.id)) as Question;
  const transfer = JSON.stringify(answer(JSON.parse(stale), extra.id, true, time));
  await d.paste(transfer);
  click("See the score");
  const check = () => {
    expect(d.history().mocks).toMatchObject([{ right: 15 }]);
    const cards = d.history().cards;
    for (const { id } of run.items.slice(0, 15)) expect(cards[id]).toMatchObject({ right: 1, wrong: 0 });
    expect(cards[extra.id]).toMatchObject({ right: 1 });
  };
  check();
  d.open({ ...localStorage });
  await d.paste(transfer);
  check();
});

test.each([false, true])(
  "sync later practice before or after seeing the score (retry right: %s)",
  async (rightAgain) => {
    const { d, run } = boundaryMock(false);
    const original = { ...localStorage };
    const q = asked();
    choose(q.answers[0]);
    const corrected = { ...localStorage };
    time = run.ends;
    d.open(original);
    click("See the score");
    click("Back to today");
    click("Practice");
    click("Repeat missed questions");
    time += 60_000;
    choose(q.answers[rightAgain ? 0 : 1]);
    click("Stop here");
    d.open({ ...localStorage });
    const practice = await d.copy();
    const results = [];
    for (const pasteFirst of [false, true]) {
      d.open(corrected);
      if (pasteFirst) await d.paste(practice);
      click("See the score");
      if (!pasteFirst) await d.paste(practice);
      expect(d.history().mocks).toMatchObject([{ right: 15 }]);
      const card = d.history().cards[q.id];
      expect(card).toMatchObject({ right: rightAgain ? 2 : 1, wrong: rightAgain ? 0 : 1, last: rightAgain, t: time });
      results.push(card);
      click("Back to today");
      expect(!!screen.queryByRole("button", { name: "Repeat 1 missed question" })).toBe(!rightAgain);
    }
    expect(results[1]).toEqual(results[0]);
  },
);

/** Copy a score after leaving the mock review for another practice round. */
async function completedCopy(passing: boolean) {
  const { d, run } = boundaryMock(!passing);
  const old = { ...localStorage };
  const q = asked();
  choose(q.answers[passing ? 0 : 1]);
  click("Question 20, unanswered");
  click("Finish");
  beat();
  click("Finish and see the score");
  click("Keep studying");
  click("Stop here");
  d.open({ ...localStorage });
  const copy = await d.copy();
  expect(JSON.parse(copy).round).toBeUndefined();
  d.open(old);
  return { d, run, q, copy };
}

test.each([true, false])(
  "progress-only transfer verdict: sync completed mock without active round (pass: %s)",
  async (passing) => {
    const { d, run, copy } = await completedCopy(passing);
    time = run.ends;
    await d.paste(copy);
    const verdict = passing ? "15 of 20, pass" : "14 of 20, not yet";
    expect(screen.getByText(verdict)).toBeTruthy();
    expect(d.round()).toBeNull();
    d.open({ ...localStorage });
    expect(screen.queryByRole("button", { name: "See the score" })).toBeNull();
    expect(screen.getByText(verdict)).toBeTruthy();
    expect(d.history().mocks).toMatchObject([{ right: passing ? 15 : 14 }]);
  },
);

test("sync completed mock cannot be graded twice", async () => {
  const { d, q, copy } = await completedCopy(false);
  click("Continue");
  await d.paste(copy);
  if (screen.queryByRole("button", { name: "Flag for review" })) {
    click("Flag for review");
    click("Question 20, unanswered");
    click("Flag for review");
    click("Finish");
    beat();
    click("Finish and see the score");
  }
  d.open({ ...localStorage });
  expect(d.round()).toBeNull();
  expect(d.history().mocks).toMatchObject([{ right: 14 }]);
  expect(d.history().cards[q.id]).toMatchObject({ right: 0, wrong: 1 });
  for (const { right, wrong } of Object.values(d.history().cards as Progress["cards"])) expect(right + wrong).toBe(1);
});

test.each([true, false])("stale tab timeout revision uses the stored answer (pass: %s)", (passing) => {
  vi.useFakeTimers();
  const { d, run } = boundaryMock(!passing);
  run.revision = (run.revision ?? 0) + 1;
  run.items[14].pick = right()[passing ? 0 : 1];
  localStorage.setItem("paperbeaver-run", JSON.stringify(run));
  time = run.ends;
  act(() => void vi.advanceTimersByTime(1000));
  expect(d.round().done.items[14].pick).toBe(run.items[14].pick);
  expect(d.history().mocks).toMatchObject([{ right: passing ? 15 : 14, revision: run.revision }]);
});

test("storage permission lost at timeout still shows the verdict", () => {
  vi.useFakeTimers();
  const { run } = boundaryMock(true);
  const denied = () => {
    throw new DOMException("Blocked", "SecurityError");
  };
  vi.spyOn(Storage.prototype, "getItem").mockImplementation(denied);
  vi.spyOn(Storage.prototype, "setItem").mockImplementation(denied);
  vi.spyOn(Storage.prototype, "removeItem").mockImplementation(denied);
  time = run.ends;
  act(() => void vi.advanceTimersByTime(1000));
  expect(screen.getByText("15 of 20")).toBeTruthy();
  expect(screen.getByText(/Time is up/)).toBeTruthy();
  expect(screen.getAllByText(/does not save your progress/).length).toBeGreaterThan(0);
});

test.each([true, false])(
  "sync completed mock without round preserves verdict after local timeout (pass: %s)",
  async (passing) => {
    const { d, run, copy } = await completedCopy(passing);
    time = run.ends;
    d.open({ ...localStorage });
    click("See the score");
    click("Back to today");
    await d.paste(copy);
    await d.paste(copy);
    expect(d.round()).toBeNull();
    d.open({ ...localStorage });
    expect(screen.getByText(passing ? "15 of 20, pass" : "14 of 20, not yet")).toBeTruthy();
    expect(d.history().mocks).toMatchObject([{ right: passing ? 15 : 14 }]);
  },
);

test("equal revision transfers keep the review and stored grades together", async () => {
  const { d, run } = boundaryMock(false);
  const original = { ...localStorage };
  const q = asked();
  click("Flag for review");
  const flagged = { ...localStorage };
  d.open(original);
  click("Continue");
  choose(q.answers[0]);
  const corrected = { ...localStorage };
  time = run.ends;
  const finished = async (snapshot: Record<string, string>) => {
    d.open(snapshot);
    click("See the score");
    return { copy: await d.copy(), saved: { ...localStorage } };
  };
  const a = await finished(flagged);
  const b = await finished(corrected);
  for (const [local, incoming] of [
    [a, b],
    [b, a],
  ]) {
    d.open(local.saved);
    await d.paste(incoming.copy);
    await d.paste(incoming.copy);
    d.open({ ...localStorage });
    const { mocks, cards } = d.history();
    expect(mocks).toHaveLength(1);
    const pass = mocks[0].right === 15;
    expect(d.round().done.items[14].pick).toBe(q.answers[pass ? 0 : 1]);
    expect(cards[q.id].last).toBe(pass);
    expect(Object.keys(cards)).toHaveLength(15);
  }
});

test("sync retires a superseded score in a second tab that still shows the result", async () => {
  const { d, run, copy } = await completedCopy(false);
  time = run.ends;
  d.open({ ...localStorage });
  click("See the score");
  expect(screen.getByText("15 of 20")).toBeTruthy();
  localStorage.removeItem("paperbeaver-run");
  localStorage.setItem("paperbeaver-progress", copy);
  act(() => {
    window.dispatchEvent(new StorageEvent("storage", { key: "paperbeaver-run", newValue: null }));
    window.dispatchEvent(new StorageEvent("storage", { key: "paperbeaver-progress", newValue: copy }));
  });
  expect(screen.queryByText("15 of 20")).toBeNull();
  expect(screen.getByText("14 of 20, not yet")).toBeTruthy();
});

test("equal revision and score with different blanks still grade only the reviewed answers", async () => {
  const { d, run } = boundaryMock(true);
  const other: Run = d.round();
  other.items[14].pick = null;
  const sixteenth = other.items[15];
  sixteenth.pick = (QUESTIONS.find((x) => x.id === sixteenth.id) as Question).answers[0];
  time = run.ends;
  const finish = async (r: Run) => {
    d.open({ "paperbeaver-run": JSON.stringify(r) });
    click("See the score");
    return { saved: { ...localStorage }, copy: await d.copy() };
  };
  const a = await finish(run);
  const b = await finish(other);
  for (const [local, incoming] of [
    [a, b],
    [b, a],
  ]) {
    d.open(local.saved);
    await d.paste(incoming.copy);
    d.open({ ...localStorage });
    const { cards, mocks } = d.history();
    expect(mocks).toMatchObject([{ right: 15 }]);
    const picked = (d.round().done as Run).items.filter((x) => x.pick !== null).map((x) => x.id);
    expect(Object.keys(cards).sort()).toEqual(picked.sort());
  }
});

test("sync a new revision dismisses a confirmation about the previous answers", async () => {
  const { d } = boundaryMock(true);
  const before = { ...localStorage };
  click("Question 1, answered");
  const newer = await d.copy();
  d.open(before);
  click("Continue");
  click("Question 20, unanswered");
  click("Finish");
  await d.paste(newer);
  expect(d.round().at).toBe(0);
  expect(screen.queryByRole("alertdialog")).toBeNull();
  expect(screen.getAllByRole("radio").every((radio) => !radio.matches(":disabled"))).toBe(true);
});

test("sync practice both ways keeps picks, guesses and progress and rejects an older round", async () => {
  const d = devices();
  localStorage.setItem("unrelated", "do not copy");
  click("Start today’s questions");
  const first = asked();
  choose(first.answers[0]);
  click("I guessed");
  click("Next");
  const round = d.round();
  const mac = { ...localStorage };
  const early = await d.copy();
  expect(early).not.toContain("do not copy");
  const other = QUESTIONS.find((q) => q.id !== first.id && q.id !== asked().id) as Question;
  d.open({ "paperbeaver-progress": pack(answer(EMPTY, other.id, true, NOW)) });
  await d.paste();
  expect(d.round()).toEqual(round);
  expect(d.history().cards[first.id].guess.on).toBe(true);
  choose(right()[1]);
  const later = d.round();
  await d.copy();
  d.open(mac);
  await d.paste();
  expect(d.round()).toEqual(later);
  expect(d.history().cards[other.id].right).toBe(1);
  await d.paste(early);
  expect(d.round()).toEqual(later);
});

test("sync mock both ways preserves the deadline and pending guesses, then imports a score once", async () => {
  const d = devices();
  click("Take a mock test");
  const first = asked();
  choose(first.answers[0]);
  click("I guessed");
  click("Flag for review");
  const mac = { ...localStorage };
  const active = await d.copy();
  time += 60_000;
  d.open();
  await d.paste();
  expect(screen.getByRole("timer").textContent).toBe("44:00 left");
  expect(screen.getByRole("button", { name: "Flag for review", pressed: true })).toBeTruthy();
  expect(control("I guessed").getAttribute("aria-pressed")).toBe("true");
  expect(page()).not.toContain(first.why);
  click("Next");
  choose(right()[0]);
  const round = d.round();
  const phone = { ...localStorage };
  await d.copy();
  d.open(mac);
  await d.paste();
  expect(d.round()).toEqual(round);
  expect(Object.keys(d.history().cards)).toHaveLength(0);
  time = round.ends + 1;
  cleanup();
  render(<App now={now} />);
  expect(screen.getByText("2 of 20")).toBeTruthy();
  await d.copy();
  d.open(phone);
  await d.paste();
  await d.paste();
  await d.paste(active);
  expect(d.round().done.items).toEqual(round.items);
  expect(d.history().mocks).toMatchObject([{ at: round.ends, right: 2 }]);
  expect(d.history().cards[first.id].guess.on).toBe(true);
});

test("sync rejects a broken transfer and protects a different open mock", async () => {
  const d = devices();
  click("Start today’s questions");
  choose(right()[0]);
  const practice = await d.copy();
  d.open();
  click("Take a mock test");
  choose(right()[0]);
  const mock = d.round();
  const broken = JSON.parse(practice);
  broken.round.run.items[0].options = ["bogus"];
  await d.paste(JSON.stringify(broken));
  expect(d.history()).toBeNull();
  expect(d.round()).toEqual(mock);
  await d.paste(practice);
  expect(d.round()).toEqual(mock);
  expect(page()).toContain("Finish or stop");
});

test("sync a stale timeout cannot undo a corrected mock answer or duplicate its score", async () => {
  const d = devices();
  click("Take a mock test");
  const first = asked();
  choose(first.answers[1]);
  const stale = { ...localStorage };
  await d.copy();
  d.open();
  await d.paste();
  choose(first.answers[0]);
  click("I guessed");
  for (let i = 1; i < 20; i++) click(i === 1 ? "Next" : "Skip");
  click("Finish");
  beat();
  click("Finish and see the score");
  const finished = { ...localStorage };
  const good = await d.copy();
  time += EXAM.minutes * 60_000;
  d.open(stale);
  click("See the score");
  const expired = await d.copy();
  await d.paste(good);
  expect(d.history().cards[first.id].last).toBe(true);
  d.open(finished);
  await d.paste(expired);
  expect(d.history().cards[first.id].guess.on).toBe(true);
  expect(d.history().mocks).toMatchObject([{ right: 1 }]);
  expect(d.round().done.items[0].pick).toBe(first.answers[0]);
});

test.each(["paperbeaver-run", "paperbeaver-progress"])(
  "sync reports a failed %s write and a retry survives reload",
  async (key) => {
    const d = devices();
    click("Start today’s questions");
    choose(right()[0]);
    const round = d.round();
    await d.copy();
    d.open();
    const write = Storage.prototype.setItem;
    const blocked = vi.spyOn(Storage.prototype, "setItem").mockImplementation(function (this: Storage, k, v) {
      if (k === key) throw Error("full");
      write.call(this, k, v);
    });
    await d.paste();
    expect(screen.getByText(/Could not save/)).toBeTruthy();
    expect(d.round()).toBeNull();
    blocked.mockRestore();
    await d.paste();
    cleanup();
    render(<App now={now} />);
    expect(d.round()).toEqual(round);
    expect(d.history().cards[round.items[0].id].right).toBe(1);
  },
);

test("sync keeps a newer practice review when adding an older result", async () => {
  studied(1);
  const older = { ...localStorage };
  const d = devices();
  const complete = async () => {
    d.open(older);
    click("Keep studying");
    choose(right()[0]);
    click("Finish");
    return d.copy();
  };
  const first = await complete();
  time += 60000;
  await complete();
  const last = d.round();
  await d.paste(first);
  expect(d.round()).toEqual(last);
});

test("sync waits for the paste decision even if a mock expires during it", async () => {
  const d = devices();
  const other = answer(EMPTY, QUESTIONS[0].id, true, NOW);
  click("Take a mock test");
  let resolve!: (text: string) => void;
  vi.spyOn(navigator.clipboard, "readText").mockReturnValue(
    new Promise<string>((r) => {
      resolve = r;
    }),
  );
  vi.useFakeTimers({ toFake: ["setInterval", "clearInterval"] });
  choose(right()[0]);
  await d.paste();
  time += EXAM.minutes * 60000;
  act(() => {
    vi.advanceTimersByTime(1100);
  });
  expect(d.round().done.timedOut).toBe(true);
  await act(async () => {
    resolve(pack({ ...other, ticks: { example: { t: NOW, on: true } } }));
  });
  expect(d.history().ticks.example).toBeTruthy();
});

test("sync a mock never starts with extra time if the receiving clock is behind", async () => {
  const d = devices();
  click("Take a mock test");
  const round = d.round();
  await d.copy();
  d.open();
  time -= 60_000;
  await d.paste();
  expect(screen.getByText(/Check the date and time/)).toBeTruthy();
  expect(d.round()).toBeNull();
  time = NOW;
  await d.paste();
  expect(d.round().ends).toBe(round.ends);
});

test("sync lets the learner paste directly when Safari blocks a clipboard read", async () => {
  const d = devices();
  click("Take a mock test");
  const round = d.round();
  const text = await d.copy();
  d.open();
  vi.spyOn(navigator.clipboard, "readText").mockRejectedValue(Error("permission"));
  await d.paste();
  fireEvent.paste(screen.getByLabelText("Paste session here"), { clipboardData: { getData: () => text } });
  expect(d.round()).toEqual(round);
  expect(page()).not.toContain(text);
});

test("sync after zero scores newer picks once even when an abandoned copy already expired", async () => {
  const d = devices();
  click("Take a mock test");
  const first = asked();
  choose(first.answers[1]);
  const mac = { ...localStorage };
  await d.copy();
  d.open();
  await d.paste();
  choose(first.answers[0]);
  click("Next");
  choose(right()[0]);
  await d.copy();
  time += EXAM.minutes * 60000;
  d.open(mac);
  click("See the score");
  expect(screen.getByText("0 of 20")).toBeTruthy();
  await d.paste();
  await d.paste();
  expect(d.history().mocks).toMatchObject([{ right: 2 }]);
  expect(d.history().cards[first.id]).toMatchObject({ right: 1, wrong: 0 });
  expect(d.round().done.timedOut).toBe(true);
  expect(screen.getByText("2 of 20")).toBeTruthy();
});

test("sync a timeout with identical picks keeps the early review and later practice", async () => {
  const d = devices();
  click("Take a mock test");
  const first = asked();
  choose(first.answers[1]);
  for (let i = 1; i < 20; i++) click(i === 1 ? "Next" : "Skip");
  const mac = { ...localStorage };
  await d.copy();
  d.open();
  await d.paste();
  click("Finish");
  beat();
  click("Finish and see the score");
  const result = { ...localStorage };
  click("Back to today");
  click("Practice");
  click("Repeat missed questions");
  choose(first.answers[0]);
  click("Finish");
  const practiced = { ...localStorage };
  time += EXAM.minutes * 60000;
  d.open(mac);
  click("See the score");
  const stale = await d.copy();
  d.open(practiced);
  await d.paste(stale);
  expect(d.history().cards[first.id].last).toBe(true);
  d.open(result);
  await d.paste(stale);
  expect(d.round().done.timedOut).toBeUndefined();
});

test("sync a pending Safari paste cannot bring back progress after deletion", async () => {
  const d = devices();
  click("Take a mock test");
  const text = await d.copy();
  d.open();
  let resolve!: (text: string) => void;
  vi.spyOn(navigator.clipboard, "readText").mockReturnValue(
    new Promise<string>((r) => {
      resolve = r;
    }),
  );
  await d.paste();
  click("Delete my data");
  click("Delete everything");
  await act(async () => {
    resolve(text);
  });
  expect(d.round()).toBeNull();
  expect(d.history()).toBeNull();
});

test("sync keeps later practice but replaces the expired copy’s wrong grade", async () => {
  const d = devices();
  click("Take a mock test");
  const first = asked();
  choose(first.answers[1]);
  const mac = { ...localStorage };
  await d.copy();
  d.open();
  await d.paste();
  choose(first.answers[0]);
  for (let i = 1; i < 20; i++) click(i === 1 ? "Next" : "Skip");
  click("Finish");
  beat();
  click("Finish and see the score");
  await d.copy();
  time += EXAM.minutes * 60_000;
  d.open(mac);
  click("See the score");
  click("Back to today");
  click("Practice");
  click("Repeat missed questions");
  choose(first.answers[0]);
  click("Finish");
  await d.paste();
  await d.paste();
  expect(d.history().cards[first.id]).toMatchObject({ last: true, right: 2, wrong: 0, box: 1 });
});

test("sync keyboard input cannot answer a question, and old copy messages clear", async () => {
  const d = devices();
  click("Start today’s questions");
  vi.spyOn(navigator.clipboard, "readText").mockRejectedValue(Error("permission"));
  await d.paste();
  fireEvent.keyDown(screen.getByLabelText("Paste session here"), { key: "1" });
  expect(d.round().items[0].pick).toBeNull();
  await d.copy();
  expect(screen.getByText(/Copied\. Tap/)).toBeTruthy();
  choose(right()[0]);
  expect(screen.queryByText(/Copied\. Tap/)).toBeNull();
});
