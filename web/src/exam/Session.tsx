import { type ReactNode, useEffect, useRef, useState } from "react";
import { type Tap, tapTime } from "../tap";
import { Bar, Button, Out, RadioOption } from "../ui/kit";
import {
  answer,
  type Choice,
  CROWN,
  EXAM,
  friendly,
  GUIDE,
  HOLDERS,
  options,
  type Progress,
  passed,
  type Question,
  question,
  STUDY_BATCH,
  TOPICS,
} from "./core";

/** The lists that scripts/check-guide.mjs counts as late, as the warning names them. */
const LATE_LISTS: Record<string, string> = {
  [CROWN[1]]: "the Governor General’s",
  [HOLDERS[1]]: "the Saskatchewan legislative library’s",
};

export interface Item extends Choice {
  id: string;
  options: string[];
  pick: string | null;
  /** A reminder within this mock. Independent of the guess that schedules a future review. */
  flagged?: boolean;
}
/** Saved in this browser as it changes, so a refresh never loses a test. */
export interface Run {
  /** One round across device switches. Older browser saves have neither field. */
  id?: number;
  revision?: number;
  finishedAt?: number;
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

/** Grade the picked answers once, against the history that went with the round. */
export function gradeMock(p: Progress, r: Run, at: number): Progress {
  const round = r.id ?? r.ends;
  // A transfer on Today can settle this revision before the learner opens its score.
  if (p.mocks.some((m) => m.round === round && (m.revision ?? 0) >= (r.revision ?? 0))) return p;
  const picked = r.items.filter((x) => x.pick !== null);
  const next = picked.reduce((q, x) => answer(q, x.id, isRight(x), at, { ...x, round }), p);
  const mark = { at, right: score(r.items), of: r.items.length, round, revision: r.revision ?? 0 };
  return { ...next, mocks: [...next.mocks, mark].slice(-50) };
}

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
      {!q.also && q.source && LATE_LISTS[q.source] && (
        <p className="quote">
          This answer rests on one list, {LATE_LISTS[q.source]}, which can be months late. Check it on the province’s or
          territory’s own website.
        </p>
      )}
    </>
  );
}

interface Guesses {
  cards: Progress["cards"];
  mark: (id: string, on: boolean) => void;
}

function Guess({
  on,
  toggle,
  mock = false,
  retry = false,
}: {
  on: boolean;
  toggle: () => void;
  mock?: boolean;
  retry?: boolean;
}) {
  return (
    <div className="row guess">
      <Button aria-pressed={on} onClick={toggle}>
        {on && <span aria-hidden="true">✓ </span>}
        {retry ? "I guessed on the retry" : "I guessed"}
      </Button>
      {!mock && <span className="small">{on ? "Added to Today" : "Review sooner"}</span>}
    </div>
  );
}

function CorrectGuess({ item, guesses, retry }: { item: Item; guesses: Guesses; retry?: boolean }) {
  const card = guesses.cards[item.id];
  if (!card?.last || item.attempt === undefined || card.attempt !== item.attempt) return null;
  const on = card.guess?.on === true;
  return <Guess on={on} retry={retry} toggle={() => guesses.mark(item.id, !on)} />;
}

function PracticeLabel() {
  return (
    <div className="practice-label">
      <strong>paperbeaver</strong>
      <span>
        <span className="practice-prefix">Practice only · </span>Not an official test
      </span>
    </div>
  );
}

function Flag() {
  return (
    <svg aria-hidden="true" viewBox="0 0 20 20" width="18" height="18" fill="currentColor">
      <path d="M3 2h2v16H3zM5 3h12l-3 4 3 4H5z" />
    </svg>
  );
}

function QuestionList({ run, go }: { run: Run; go: (at: number) => void }) {
  const blanks = run.items.filter((x) => x.pick === null).length;
  const flags = run.items.filter((x) => x.flagged).length;
  return (
    <aside className="question-list" aria-label="Review questions">
      <strong>Review questions</strong>
      <p className="small">
        {blanks} unanswered · {flags} flagged
      </p>
      <div className="numbers">
        {run.items.map((x, i) => (
          <Button
            key={x.id}
            aria-current={i === run.at ? "step" : undefined}
            aria-label={`Question ${i + 1}, ${x.pick === null ? "unanswered" : "answered"}${x.flagged ? ", flagged" : ""}`}
            className={x.pick === null ? "" : "answered"}
            onClick={() => go(i)}
          >
            {i + 1}
            {x.flagged && <Flag />}
          </Button>
        ))}
      </div>
      <p className="small">Select a number to revisit a question.</p>
    </aside>
  );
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
  answered: (item: Item) => void;
  finish: (r: Run) => void;
  stop: () => void;
}) {
  const mock = run.mode === "mock";
  const [left, setLeft] = useState(() => run.ends - now());
  // A confirmation applies only to the answers visible when it opened.
  const [prompt, setPrompt] = useState<{ run: Run; action: "stop" | "finish" } | null>(null);
  const asking = prompt?.run === run ? prompt.action : null;
  const it = run.items[run.at];
  const q = question(it.id) as Question;
  const shown = !mock && it.pick !== null;
  const right = isRight(it);
  const lastOne = run.at + 1 === run.items.length;
  const count = run.items.filter((x) => x.pick !== null).length;
  const blank = run.items.length - count;
  const heading = useRef<HTMLHeadingElement>(null);
  const options = useRef<HTMLFieldSetElement>(null);
  const next = useRef<HTMLButtonElement>(null);
  const stay = useRef<HTMLButtonElement>(null);
  // A question moves the buttons: the rest of a double tap must not press one. Its buttons wait 0.5 s.
  // A press is timed by its own tap: a busy page can handle it much later. The box's opening is timed
  // by when the page handled that click, so a touch the page already had cannot count as a later one.
  const asked = useRef(Number.NEGATIVE_INFINITY);
  // A click can arrive between the deadline and the next clock update.
  const expired = () => {
    if (!mock || now() < run.ends) return false;
    finish({ ...run, timedOut: true });
    return true;
  };
  const settled = (tap: Tap) => !expired() && tapTime(tap) - asked.current > 500;
  const ask = (question: "finish" | "stop", tap: Tap) => {
    if (expired()) return;
    asked.current = tap.timeStamp;
    setPrompt({ run, action: question });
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
  // biome-ignore lint/correctness/useExhaustiveDependencies: focus a new question or return from Keep going
  useEffect(() => {
    if (asking) return;
    heading.current?.focus({ preventScroll: true });
    window.scrollTo?.(0, 0);
  }, [run.at, asking]);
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
    if (expired() || shown || it.pick === o) return;
    // A different choice is a new attempt. Discard any pending guess on the previous choice.
    const picked = { ...it, pick: o, attempt: Math.random(), guessed: undefined };
    const items = run.items.map((x, i) => (i === run.at ? picked : x));
    if (!mock) {
      answered(picked);
      // A missed question comes back at the end of the round.
      if (!isRight(picked)) items.push(makeItem(it.id));
    }
    change({ ...run, items });
  };
  const go = (at: number) => {
    if (expired()) return;
    if (at !== run.at) return change({ ...run, at });
    heading.current?.focus({ preventScroll: true });
    window.scrollTo?.(0, 0);
  };
  const toggle = (key: "flagged" | "guessed") => {
    if (expired()) return;
    change({ ...run, items: run.items.map((x, i) => (i === run.at ? { ...x, [key]: !x[key] } : x)) });
  };
  const forward = (tap: Tap) => {
    if (!lastOne) go(run.at + 1);
    else if (mock) ask("finish", tap);
    else finish(run);
  };
  const keys = useRef((_: KeyboardEvent) => {});
  keys.current = (e) => {
    if (e.target instanceof HTMLInputElement && e.target.type !== "radio") return;
    if (asking || e.repeat || e.metaKey || e.ctrlKey || e.altKey) return;
    if (e.target instanceof Element && e.target !== document.body && !e.target.closest(".session")) return;
    const index = Number(e.key) - 1;
    if (shown || !it.options[index]) return;
    // Use the same control as a click so the next arrow key starts at this answer.
    if (mock) options.current?.querySelectorAll("input")[index]?.click();
    else pick(it.options[index]);
  };
  useEffect(() => {
    const on = (e: KeyboardEvent) => keys.current(e);
    window.addEventListener("keydown", on);
    return () => window.removeEventListener("keydown", on);
  }, []);

  const warn = mock && left <= EXAM.warnMinutes * 60_000;
  return (
    <section className={mock ? "session mock" : "session"}>
      <div className="session-top">
        <PracticeLabel />
        <div className="row session-heading">
          <h1>{run.title}</h1>
          {mock && (
            <span className={`timer${warn ? " late" : ""}`} role="timer" aria-label="Time left">
              {clock(left)} left
            </span>
          )}
        </div>
      </div>
      <div className="session-body">
        <div>
          <div className="question-count">
            <strong>
              Question {run.at + 1} of {run.items.length}
            </strong>
            {!mock && run.title !== TOPICS[q.topic] && <span>{TOPICS[q.topic]}</span>}
            {mock && <span>{count} answered</span>}
          </div>
          <Bar label="Answered" value={count} max={run.items.length} />
          <output className="notice-slot">{warn && <span className="notice">5 minutes or less left.</span>}</output>

          <h2 className="question" id="question" ref={heading} tabIndex={-1}>
            {q.q}
          </h2>
          <fieldset ref={options} className="options" disabled={!!asking} aria-labelledby="question">
            <legend>Select one answer</legend>
            {it.options.map((o, i) => {
              const label = (
                <>
                  <span className="key" aria-hidden="true">
                    {i + 1}
                  </span>
                  <span>{o}</span>
                </>
              );
              if (mock)
                return (
                  <RadioOption key={o} checked={o === it.pick} onChange={() => pick(o)}>
                    {label}
                  </RadioOption>
                );
              const state = !shown ? "" : o === q.answers[0] ? "right" : o === it.pick ? "wrong" : "";
              return (
                <Button
                  key={o}
                  kind="option"
                  className={state}
                  aria-pressed={o === it.pick}
                  disabled={shown}
                  onClick={() => pick(o)}
                >
                  {label}
                  {state === "right" && <b className="mark">Right answer</b>}
                  {state === "wrong" && <b className="mark">Your answer</b>}
                </Button>
              );
            })}
          </fieldset>
          {mock && !asking && (
            <div className="row review-tools">
              <Button aria-pressed={it.flagged === true} onClick={() => toggle("flagged")}>
                <Flag /> Flag for review
              </Button>
              {it.pick !== null && <Guess mock on={it.guessed === true} toggle={() => toggle("guessed")} />}
            </div>
          )}
          <div aria-live="polite">
            {shown && (
              <div className={`why ${right ? "good" : "bad"}`}>
                <b>{right ? "Right." : "Not right. This one comes back at the end of the round."}</b>
                <Why q={q} />
                {right && <CorrectGuess item={it} guesses={guesses} />}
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
              {asking === "finish" && run.items.some((x) => x.flagged) && (
                <p>Some questions are flagged. Choose Keep going to review them.</p>
              )}
              <div className="row">
                <Button ref={stay} onClick={(e) => settled(e) && setPrompt(null)}>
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
            <div className={shown ? "row foot explained" : "row foot"}>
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
        </div>
        {mock && !asking && <QuestionList run={run} go={go} />}
      </div>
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
  sync,
}: {
  sync: ReactNode;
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
  const last = new Map(run.items.map((x) => [x.id, x]));
  const ok = mock ? passed(right) : wrong.length === 0;
  const card = (x: Item) => {
    const q = question(x.id) as Question;
    const attempt = last.get(x.id) ?? x;
    return (
      <article key={x.id} className="review">
        <h3>{q.q}</h3>
        {!isRight(x) && <p className="bad">Your answer: {x.pick ?? "none"}</p>}
        <p className="good">Right answer: {q.answers[0]}</p>
        <Why q={q} />
        {isRight(attempt) && <CorrectGuess item={attempt} guesses={guesses} retry={attempt !== x} />}
      </article>
    );
  };
  return (
    <section>
      <PracticeLabel />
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
      {sync}
      {wrong.length > 0 && <h2>Review what you missed ({wrong.length})</h2>}
      {wrong.map(card)}
      {right > 0 && <h2>Review what you got right ({right})</h2>}
      {firsts.filter(isRight).map(card)}
    </section>
  );
}
