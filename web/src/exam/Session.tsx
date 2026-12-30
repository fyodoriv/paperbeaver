import { useEffect, useRef, useState } from "react";
import { Bar, Button, Out } from "../ui/kit";
import {
  CROWN,
  EXAM,
  friendly,
  GUIDE,
  options,
  type Progress,
  passed,
  type Question,
  question,
  STUDY_BATCH,
  TOPICS,
} from "./core";

export interface Item {
  id: string;
  options: string[];
  pick: string | null;
  /** Kept in the open mock until the test is scored or discarded. */
  guessed?: boolean;
}
/** Saved in this browser as it changes, so a refresh never loses a test. */
export interface Run {
  mode: "mock" | "practice";
  title: string;
  items: Item[];
  at: number;
  ends: number;
  timedOut?: boolean;
}

export const makeItem = (id: string, random = Math.random): Item => ({
  id,
  options: options(question(id) as Question, random),
  pick: null,
});
export const isRight = (x: Item) => x.pick === question(x.id)?.answers[0];
export const score = (items: Item[]) => items.filter(isRight).length;

/** A saved run is used only when every part of it still makes sense. */
export function cleanRun(raw: unknown): Run | null {
  const r = raw as Run | null;
  if (!r || (r.mode !== "mock" && r.mode !== "practice") || !Array.isArray(r.items) || !r.items.length) return null;
  const good = r.items.every(
    (x) =>
      x &&
      question(x.id) &&
      Array.isArray(x.options) &&
      x.options.includes(question(x.id)?.answers[0] ?? "") &&
      (x.pick === null || typeof x.pick === "string"),
  );
  return good && Number.isInteger(r.at) && r.items[r.at] && typeof r.ends === "number" ? r : null;
}

const clock = (ms: number) => {
  const s = Math.max(0, Math.ceil(ms / 1000));
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
};

/** Why the answer is right, with the guide's own words. */
export function Why({ q }: { q: Question }) {
  return (
    <>
      <p>{q.why}</p>
      {q.quote && (
        <p className="quote">
          The guide says: “{q.quote}” <Out href={`${GUIDE}/${q.chapter}.html`}>Read this chapter</Out>
        </p>
      )}
      {q.now && (
        <p className="quote">
          Changed since the guide: {q.now.text} Checked on {friendly(q.now.checked, "numeric")}. Check it again in the
          week of your test. <Out href={q.now.source}>Official page</Out>
        </p>
      )}
      {q.source && q.checked && (
        <p className="quote">
          Checked on {friendly(q.checked, "numeric")}. Check it again in the week of your test.{" "}
          <Out href={q.source}>Official page</Out>
        </p>
      )}
      {q.source === CROWN[1] && !q.also && (
        <p className="quote">
          This answer rests on one list, the Governor General’s, which can be months late. Check it on the province’s
          own website.
        </p>
      )}
    </>
  );
}

interface Guesses {
  cards: Progress["cards"];
  mark: (id: string, on: boolean) => void;
}

function Guess({ on, toggle, mock = false }: { on: boolean; toggle: () => void; mock?: boolean }) {
  return (
    <div className="row guess">
      <Button aria-pressed={on} onClick={toggle}>
        {on && <span aria-hidden="true">✓ </span>}I guessed
      </Button>
      {!mock && <span className="small">{on ? "Added to Today" : "Review sooner"}</span>}
    </div>
  );
}

function CorrectGuess({ id, guesses }: { id: string; guesses: Guesses }) {
  const card = guesses.cards[id];
  if (!card?.last) return null;
  const on = card.guess?.on === true;
  return <Guess on={on} toggle={() => guesses.mark(id, !on)} />;
}

export function Session({
  run,
  guesses,
  now,
  change,
  answered,
  finish,
  stop,
}: {
  run: Run;
  guesses: Guesses;
  now: () => number;
  change: (r: Run) => void;
  /** Practice mode: called once for each answer. */
  answered: (id: string, right: boolean) => void;
  finish: (r: Run) => void;
  stop: () => void;
}) {
  const mock = run.mode === "mock";
  const [left, setLeft] = useState(() => run.ends - now());
  const [asking, setAsking] = useState<"stop" | "finish" | null>(null);
  const it = run.items[run.at];
  const q = question(it.id) as Question;
  const shown = !mock && it.pick !== null;
  const right = isRight(it);
  const lastOne = run.at + 1 === run.items.length;
  const count = run.items.filter((x) => x.pick !== null).length;
  const blank = run.items.length - count;
  const heading = useRef<HTMLHeadingElement>(null);
  const next = useRef<HTMLButtonElement>(null);
  const stay = useRef<HTMLButtonElement>(null);
  // A question moves the buttons: the rest of a double tap must not press one. Its buttons wait 0.5 s.
  // The times are those of the taps themselves: a busy page can handle the second tap much later.
  const asked = useRef(Number.NEGATIVE_INFINITY);
  const settled = (tap: { timeStamp: number }) => tap.timeStamp - asked.current > 500;
  const ask = (question: "finish" | "stop", tap: { timeStamp: number }) => {
    asked.current = tap.timeStamp;
    setAsking(question);
  };

  useEffect(() => {
    if (!mock) return;
    const tick = () => {
      const ms = run.ends - now();
      setLeft(ms);
      if (ms <= 0) finish({ ...run, timedOut: true });
    };
    tick();
    const id = setInterval(tick, 1000);
    return () => clearInterval(id);
  }, [mock, run, now, finish]);
  // biome-ignore lint/correctness/useExhaustiveDependencies: a new question moves the focus to it
  useEffect(() => {
    heading.current?.focus({ preventScroll: true });
    window.scrollTo?.(0, 0);
  }, [run.at]);
  useEffect(() => {
    if (shown) next.current?.focus({ preventScroll: true });
  }, [shown]);
  useEffect(() => {
    if (!asking) return;
    stay.current?.focus({ preventScroll: true });
    // The whole box, not only the focused button. Centred, though a button can still land under the finger.
    stay.current?.closest(".ask")?.scrollIntoView?.({ block: "center" });
  }, [asking]);

  const pick = (o: string) => {
    if (shown) return;
    const items = run.items.map((x, i) => (i === run.at && x.pick !== o ? { ...x, pick: o, guessed: undefined } : x));
    if (!mock) {
      const ok = o === q.answers[0];
      answered(it.id, ok);
      // A missed question comes back at the end of the round.
      if (!ok) items.push(makeItem(it.id));
    }
    change({ ...run, items });
  };
  const go = (at: number) => change({ ...run, at });
  const forward = (tap: { timeStamp: number }) => {
    if (!lastOne) go(run.at + 1);
    else if (mock) ask("finish", tap);
    else finish(run);
  };
  const keys = useRef((_: KeyboardEvent) => {});
  keys.current = (e) => {
    if (asking || e.metaKey || e.ctrlKey || e.altKey) return;
    const o = it.options[Number(e.key) - 1];
    if (o && !shown) pick(o);
  };
  useEffect(() => {
    const on = (e: KeyboardEvent) => keys.current(e);
    window.addEventListener("keydown", on);
    return () => window.removeEventListener("keydown", on);
  }, []);

  const warn = mock && left <= EXAM.warnMinutes * 60_000;
  return (
    <section className="session">
      <div className="row">
        <h1>{run.title}</h1>
        {mock && (
          <span className={`timer${warn ? " late" : ""}`} role="timer" aria-label="Time left">
            {clock(left)} left
          </span>
        )}
      </div>
      <Bar label="Answered" value={count} max={run.items.length} />
      <p className="small">
        Question {run.at + 1} of {run.items.length}
        {!mock && ` · ${TOPICS[q.topic]}`}
      </p>
      <output className="notice-slot">{warn && <span className="notice">5 minutes or less left.</span>}</output>

      <h2 className="question" ref={heading} tabIndex={-1}>
        {q.q}
      </h2>
      <div className="options">
        {it.options.map((o, i) => {
          const state = shown
            ? o === q.answers[0]
              ? "right"
              : o === it.pick
                ? "wrong"
                : ""
            : o === it.pick
              ? "picked"
              : "";
          return (
            <Button
              key={o}
              kind="option"
              className={state}
              aria-pressed={o === it.pick}
              disabled={shown}
              onClick={() => pick(o)}
            >
              <span className="key" aria-hidden="true">
                {i + 1}
              </span>
              <span>{o}</span>
              {state === "right" && <b className="mark">Right answer</b>}
              {state === "wrong" && <b className="mark">Your answer</b>}
            </Button>
          );
        })}
      </div>
      {mock && it.pick !== null && !asking && (
        <Guess
          mock
          on={it.guessed === true}
          toggle={() =>
            change({ ...run, items: run.items.map((x, i) => (i === run.at ? { ...x, guessed: !x.guessed } : x)) })
          }
        />
      )}
      <div aria-live="polite">
        {shown && (
          <div className={`why ${right ? "good" : "bad"}`}>
            <b>{right ? "Right." : "Not right. This one comes back at the end of the round."}</b>
            <Why q={q} />
            {right && <CorrectGuess id={it.id} guesses={guesses} />}
          </div>
        )}
      </div>

      {asking ? (
        <div className="ask" role="alertdialog" aria-labelledby="ask-title">
          <p id="ask-title">
            {asking === "finish"
              ? blank
                ? `${blank} ${blank === 1 ? "question has" : "questions have"} no answer. A blank answer is a wrong answer.`
                : "All questions have an answer. Finish the test?"
              : "Stop this test? Its answers are not saved."}
          </p>
          <div className="row">
            <Button ref={stay} onClick={(e) => settled(e) && setAsking(null)}>
              Keep going
            </Button>
            {asking === "finish" ? (
              <Button kind="main" onClick={(e) => settled(e) && finish(run)}>
                Finish and see the score
              </Button>
            ) : null}
            {/* From the Finish question, one more question before the test is dropped. */}
            <Button
              kind="quiet"
              onClick={(e) => {
                if (!settled(e)) return;
                if (asking === "stop") return stop();
                ask("stop", e);
              }}
            >
              Stop without a score
            </Button>
          </div>
        </div>
      ) : (
        <div className="row foot">
          <Button
            kind="quiet"
            onClick={(e) => {
              if (!mock) return stop();
              ask("stop", e);
            }}
          >
            {mock ? "Stop the test" : "Stop here"}
          </Button>
          <span className="grow" />
          {mock && run.at > 0 && <Button onClick={() => go(run.at - 1)}>Back</Button>}
          <Button ref={next} kind="main" disabled={!mock && it.pick === null} onClick={forward}>
            {lastOne ? "Finish" : mock && it.pick === null ? "Skip" : "Next"}
          </Button>
        </div>
      )}
    </section>
  );
}

export function StudyProgress({ left }: { left: number }) {
  if (!left) return <p>You’ve answered every question. Keep studying to review weaker and older answers.</p>;
  return (
    <p>
      {left} new {left === 1 ? "question" : "questions"} left.
      {left > STUDY_BATCH && ` Try ${STUDY_BATCH} more this round.`}
    </p>
  );
}

export function Result({
  run,
  guesses,
  left,
  more,
  home,
  again,
}: {
  run: Run;
  guesses: Guesses;
  left: number;
  more: () => void;
  home: () => void;
  again: () => void;
}) {
  const mock = run.mode === "mock";
  const heading = useRef<HTMLHeadingElement>(null);
  useEffect(() => {
    heading.current?.focus({ preventScroll: true });
    window.scrollTo?.(0, 0);
  }, []);
  // In practice a missed question returns: count the first try of each one.
  const firsts = run.items.filter(
    (x, i) => run.items.findIndex((y) => y.id === x.id) === i && (mock || x.pick !== null),
  );
  const right = score(firsts);
  const wrong = firsts.filter((x) => !isRight(x));
  const ok = mock ? passed(right) : wrong.length === 0;
  const card = (x: Item) => {
    const q = question(x.id) as Question;
    return (
      <article key={x.id} className="review">
        <h3>{q.q}</h3>
        {!isRight(x) && <p className="bad">Your answer: {x.pick ?? "none"}</p>}
        <p className="good">Right answer: {q.answers[0]}</p>
        <Why q={q} />
        {isRight(x) && <CorrectGuess id={x.id} guesses={guesses} />}
      </article>
    );
  };
  return (
    <section>
      <h1 ref={heading} tabIndex={-1}>
        {mock ? (ok ? "You passed this mock test" : "Not a pass yet") : "Round finished"}
      </h1>
      {run.timedOut && (
        <p className="notice">Time is up. Questions with no answer count as wrong, like in the real test.</p>
      )}
      <p className={`big ${ok ? "good" : "bad"}`}>
        {right} of {firsts.length}
      </p>
      <p>
        {mock
          ? `The pass mark is ${EXAM.pass} of ${EXAM.questions}. Aim for 18, so a hard set still passes.`
          : wrong.length
            ? "Right on the first try. The missed ones come back for review."
            : "All right on the first try."}
      </p>
      <StudyProgress left={left} />
      <div className="row">
        <Button kind="main" onClick={more}>
          Keep studying
        </Button>
        <Button onClick={home}>Back to today</Button>
        {mock && <Button onClick={again}>Take another mock test</Button>}
      </div>
      {wrong.length > 0 && <h2>Review what you missed ({wrong.length})</h2>}
      {wrong.map(card)}
      {right > 0 && <h2>Review what you got right ({right})</h2>}
      {firsts.filter(isRight).map(card)}
    </section>
  );
}
