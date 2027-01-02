import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { App } from "../App";
import { answer, bank, EMPTY, pack, TOPIC_IDS, TOPICS } from "../exam/core";
import type { Run } from "../exam/Session";
import { unpack } from "../exam/Sync";

const now = () => new Date(2028, 4, 2, 11).getTime();
const saved = (): Run => JSON.parse(localStorage.getItem("paperbeaver-run") ?? "null");

beforeEach(() => {
  localStorage.clear();
  history.replaceState(null, "", "#practice");
  vi.stubGlobal("scrollTo", vi.fn());
});
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

test.each(TOPIC_IDS)("starting %s again shuffles the same eligible questions", (topic) => {
  const ids = bank(EMPTY)
    .filter((q) => q.topic === topic)
    .map((q) => q.id);
  const random = vi.spyOn(Math, "random");
  render(<App now={now} />);
  const start = (draw: number) => {
    random.mockReturnValue(draw);
    fireEvent.click(screen.getByText(TOPICS[topic]));
    return saved().items.map((item) => item.id);
  };
  expect(start(0.999)).toEqual(ids);
  fireEvent.click(screen.getByText("Stop here"));
  const next = start(0);
  expect(next).not.toEqual(ids);
  expect(next.slice().sort()).toEqual(ids.slice().sort());
});

test("a new Today round draws again even after stopping without an answer", () => {
  history.replaceState(null, "", "#today");
  const random = vi.spyOn(Math, "random").mockReturnValue(0.999);
  render(<App now={now} />);
  const start = () => {
    fireEvent.click(screen.getByText("Start today’s questions"));
    return saved().items.map((item) => item.id);
  };
  const first = start();
  fireEvent.click(screen.getByText("Stop here"));
  random.mockReturnValue(0);
  expect(start()).not.toEqual(first);
});

test.each([2, 4])("a retry shuffles its %i choices once and keeps them on reload and sync", (size) => {
  const q = bank(EMPTY).find((q) => q.answers.length === size);
  if (!q) throw new Error(`No question with ${size} choices`);
  localStorage.setItem("paperbeaver-progress", pack(answer(EMPTY, q.id, false, now())));
  const random = vi.spyOn(Math, "random").mockReturnValue(0.999);
  const view = render(<App now={now} />);
  fireEvent.click(screen.getByText("Repeat missed questions"));
  const choices = () => screen.getAllByText((text) => q.answers.includes(text)).map((el) => el.textContent);
  const original = choices();
  random.mockReturnValue(0);
  fireEvent.click(screen.getByText(q.answers[1]));
  const [first, retry] = saved().items;
  expect(first).toMatchObject({ options: original, pick: q.answers[1] });
  expect(retry.options).not.toEqual(first.options);
  random.mockReturnValue(0.999);
  fireEvent.click(screen.getByText("Next"));
  expect(choices()).toEqual(retry.options);
  view.rerender(<App now={now} />);
  expect(choices()).toEqual(retry.options);
  const transfer = JSON.stringify({ ...EMPTY, round: { run: saved(), finished: false } });
  expect(unpack(transfer)?.round?.run.items).toEqual([first, retry]);
  view.unmount();
  render(<App now={now} />);
  expect(choices()).toEqual(retry.options);
  fireEvent.click(screen.getByText(q.answers[0]));
  expect(screen.getByText("Right.")).toBeTruthy();
});
