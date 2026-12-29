import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { App } from "../App";
import { EMPTY, EXAM, QUESTIONS, answer, pack } from "../exam/core";
import { ACTIONS, GUIDES } from "../paperwork/Guides";

const NOW = new Date(2028, 4, 2, 11).getTime();
let time = NOW;
const now = () => time;
const click = (name: string | RegExp) => fireEvent.click(screen.getByRole("button", { name }));
const right = () => {
  const q = QUESTIONS.find((x) => x.q === screen.getByRole("heading", { level: 2 }).textContent);
  if (!q) throw new Error("no question on the page");
  return q.answers;
};
const choose = (text: string) =>
  fireEvent.click(screen.getAllByRole("button").find((b) => b.children[1]?.textContent === text) as HTMLElement);

beforeEach(() => {
  time = NOW;
  localStorage.clear();
  location.hash = "";
  window.scrollTo = vi.fn(async () => {}) as never; // Chrome returns a promise
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.restoreAllMocks();
  window.claude = undefined;
});

test("a full mock test: no hints during it, pass mark and review after it", () => {
  render(<App now={now} />);
  click("Take a mock test");
  for (let i = 0; i < EXAM.questions; i++) {
    const a = right();
    choose(i < 15 ? a[0] : a[1]);
    expect(screen.queryByText("Right answer")).toBeNull();
    click(i === EXAM.questions - 1 ? "Finish" : "Next");
  }
  click("Finish and see the score");
  expect(screen.getByRole("heading", { name: "You passed this mock test" })).toBeTruthy();
  expect(screen.getByText("15 of 20")).toBeTruthy();
  expect(screen.getAllByText(/^Your answer:/)).toHaveLength(5);
  click("Back to today");
  expect(screen.getByText("15 of 20, pass")).toBeTruthy();
  expect(screen.getByRole("button", { name: "Repeat 5 missed questions" })).toBeTruthy();
});

test("stopping a mock test asks first, and keeps the test when the answer is no", () => {
  render(<App now={now} />);
  click("Take a mock test");
  click("Stop the test");
  expect(document.activeElement?.textContent).toBe("Keep going");
  click("Keep going");
  expect(screen.getByText("Question 1 of 20")).toBeTruthy();
  click("Stop the test");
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
  expect(document.querySelectorAll("[aria-pressed=true]")).toHaveLength(1);
});

test("the timer warns at 5 minutes and ends the test on the last question", () => {
  vi.useFakeTimers();
  render(<App now={now} />);
  click("Take a mock test");
  for (let i = 0; i < 19; i++) click("Skip");
  time += 41 * 60_000;
  act(() => void vi.advanceTimersByTime(1000));
  expect(screen.getByText("5 minutes or less left.")).toBeTruthy();
  time += 5 * 60_000;
  act(() => void vi.advanceTimersByTime(1000));
  expect(screen.getByText(/Time is up/)).toBeTruthy();
  expect(screen.getByText("0 of 20")).toBeTruthy();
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
  click("Guides");
  for (const a of ACTIONS) expect(screen.getByText(a.command)).toBeTruthy();
  for (const g of GUIDES) {
    click(new RegExp(`^${g.title.replace(/[()]/g, "\\$&")}`));
    const text = document.querySelector("main")?.textContent ?? "";
    expect(text).not.toContain(g.id);
    expect(text).not.toMatch(/\d{4}-\d{2}-\d{2}/);
    click("All guides");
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
  expect(screen.getByText(/does not save your progress/)).toBeTruthy();
});

test("devices share progress: nothing is saved before the store answers, then both sides merge", async () => {
  const [a, b] = QUESTIONS;
  const phone = answer(EMPTY, a.id, true, NOW);
  localStorage.setItem("loonleaf-progress", pack(answer(EMPTY, b.id, false, NOW)));
  const set = vi.fn(async (_: { body: string }) => {});
  let next: (s: unknown) => void = () => {};
  const doc = vi.fn(() => ({
    set,
    onSnapshot: (f: typeof next) => {
      next = f;
      return () => {};
    },
  }));
  window.claude = { use: async (n: string) => (n === "db" ? { doc } : { id: async () => "me" }) } as never;
  render(<App now={now} />);
  await waitFor(() => expect(doc).toHaveBeenCalledWith("data/users/me/progress"));
  const snap = (body: string, fromCache: boolean) => ({
    exists: true,
    data: () => ({ body }),
    metadata: { fromCache },
  });
  vi.useFakeTimers();
  const wait = () => act(() => vi.advanceTimersByTimeAsync(1700));
  act(() => next(snap("", true)));
  await wait();
  expect(set).not.toHaveBeenCalled();
  act(() => next(snap(pack(phone), false)));
  await wait();
  expect(set).toHaveBeenCalledTimes(1);
  const body = set.mock.calls[0][0].body;
  expect(Object.keys(JSON.parse(body).cards).sort()).toEqual([a.id, b.id].sort());
  // Our own save comes back: no second save, so two devices never answer each other forever.
  act(() => next(snap(body, false)));
  await wait();
  expect(set).toHaveBeenCalledTimes(1);
  expect(within(document.body).getByText(/shared between your devices/)).toBeTruthy();
});

test("a blank mock answer is not studied: only answered questions change the plan", () => {
  render(<App now={now} />);
  click("Take a mock test");
  choose(right()[0]);
  time += (EXAM.minutes + 1) * 60_000; // the time runs out with 19 blank
  cleanup();
  render(<App now={now} />);
  const saved = JSON.parse(localStorage.getItem("loonleaf-progress") ?? "{}");
  expect(Object.keys(saved.cards)).toHaveLength(1);
  expect(saved.mocks).toMatchObject([{ right: 1, of: 20 }]);
});

test("two tabs: a save in one tab keeps what the other tab saved", () => {
  render(<App now={now} />);
  const other = answer(EMPTY, QUESTIONS[0].id, true, NOW);
  localStorage.setItem("loonleaf-progress", pack(other));
  click("Test day");
  fireEvent.click(screen.getByLabelText("Turn off your VPN."));
  const saved = JSON.parse(localStorage.getItem("loonleaf-progress") ?? "{}");
  expect(Object.keys(saved.cards)).toEqual([QUESTIONS[0].id]);
});

test("a page left open past midnight shows the new day's work", () => {
  const seen = QUESTIONS.reduce((p, q) => answer(p, q.id, true, NOW), EMPTY);
  localStorage.setItem("loonleaf-progress", pack(seen));
  render(<App now={now} />);
  const before = document.body.textContent;
  time += 86_400_000;
  act(() => void window.dispatchEvent(new Event("focus")));
  expect(document.body.textContent).not.toBe(before);
  expect(document.body.textContent).toContain(`${QUESTIONS.length} questions`);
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
