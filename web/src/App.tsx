import { domAnimation, LazyMotion, MotionConfig } from "motion/react";
import { type MouseEvent, useCallback, useEffect, useMemo, useRef, useState } from "react";
import { countRound, countVisit } from "./count";
import {
  answer,
  EXAM,
  localDay,
  merge,
  missed,
  mockTest,
  nextStudy,
  shuffle,
  stamp,
  today,
  unseen,
  withoutMock,
} from "./exam/core";
import { Practice } from "./exam/Practice";
import { cleanRun, gradeMock, isRight, makeItem, Result, type Run, Session, score } from "./exam/Session";
import { sameRound, unpack, useSync } from "./exam/Sync";
import { TestDay } from "./exam/TestDay";
import { Today } from "./exam/Today";
import { Paperwork } from "./paperwork/Paperwork";
import { guideOf, type Route, titleOf, useRoute, VIEWS, type View, viewOf } from "./route";
import { read, useProgress, write } from "./store";
import { tapTime } from "./tap";
import { Button, Go, Out } from "./ui/kit";
import { YourData } from "./ui/YourData";

const RUN_KEY = "paperbeaver-run";
const MORE = "Keep studying";
const SAVED = {
  browser: "Your answers, dates and ticks are saved only in this browser, on this device.",
  off: "This browser does not save your progress. Use a normal window, not a private one.",
};
const realNow = () => Date.now();

export function App({ now = realNow }: { now?: () => number }) {
  const { progress, change, mark, saved, erase, erased, add } = useProgress();
  const [run, setRunState] = useState<Run | null>(() => cleanRun(read(RUN_KEY)));
  // A finished round stays in the same place as { done }, so a reload keeps its review.
  const [done, setDone] = useState<Run | null>(() => cleanRun((read(RUN_KEY) as { done?: unknown } | null)?.done));
  const open = useRef({ run, done });
  open.current = { run, done };
  const { route, go, replace, leave } = useRoute((r: Route) =>
    (r === "test" && !open.current.run) || (r === "result" && !open.current.done) ? "today" : r,
  );

  // biome-ignore lint/correctness/useExhaustiveDependencies: once for each time the page opens
  useEffect(() => countVisit(localDay(now())), []);

  const [runSaved, setRunSaved] = useState(true);
  const setRun = useCallback((r: Run | null) => {
    const next = r && { ...r, revision: (r.revision ?? 0) + 1 };
    setRunSaved(write(RUN_KEY, next));
    setRunState(next);
  }, []);
  /** Closes the round. Its page has nothing to show then. */
  const close = useCallback(() => {
    open.current = { run: null, done: null };
    setRunState(null);
    setDone(null);
    if (location.hash === "#test" || location.hash === "#result") replace("today");
  }, [replace]);
  // Deleted: a running test or a result would write its answers back.
  useEffect(() => {
    if (!erased) return;
    setRunSaved(write(RUN_KEY, null));
    close();
  }, [erased, close]);
  // The browser brings back a frozen copy of this page: its memory can be older than the storage.
  useEffect(() => {
    // Blocked storage: this memory is the only copy, so keep it.
    const on = (e: PageTransitionEvent) =>
      e.persisted && runSaved && write(RUN_KEY, read(RUN_KEY)) && location.reload();
    window.addEventListener("pageshow", on);
    return () => window.removeEventListener("pageshow", on);
  }, [runSaved]);
  // The round was answered, stopped or finished in another tab: show the same here.
  useEffect(() => {
    const on = (e: StorageEvent) => {
      if (e.key !== RUN_KEY) return;
      const r = cleanRun(read(RUN_KEY));
      if (open.current.done || (!r && open.current.run)) close();
      if (r) setRunState(r);
    };
    window.addEventListener("storage", on);
    return () => window.removeEventListener("storage", on);
  }, [close]);
  useEffect(() => {
    document.title = titleOf(route, run?.title);
  }, [route, run?.title]);

  const goOn = useRef<HTMLButtonElement>(null);
  /** A new round that waits for a yes: the open practice round is closed for it. */
  const [swap, setSwap] = useState<{ title: string; make: () => Run } | null>(null);
  const keep = useRef<HTMLButtonElement>(null);
  const tapped = useRef<HTMLButtonElement | null>(null);
  /** When that tap happened. A busy page can handle the next one much later. */
  const tappedAt = useRef(0);
  /** When the page handled it: the offer box opens then. */
  const handledAt = useRef(0);
  const tap = (e: MouseEvent) => {
    tappedAt.current = tapTime(e);
    handledAt.current = e.timeStamp;
    tapped.current = (e.target as Element).closest("button");
  };
  const asked = useRef(0);
  useEffect(() => {
    if (!swap) return;
    keep.current?.focus({ preventScroll: true });
    // Safari does not scroll to a button that gets the focus.
    keep.current?.scrollIntoView?.({ block: "center" });
  }, [swap]);
  // The offered round can be out of date after a place change or progress import.
  // biome-ignore lint/correctness/useExhaustiveDependencies: these changes are what end it
  useEffect(() => setSwap(null), [route, run, progress]);
  const begin = (r: Run) => {
    setDone(null);
    setRun({ ...r, id: Math.random() });
    // "Take another": the new test takes the place of the old score.
    route === "result" ? replace("test") : go("test");
  };
  /** A practice round with answers is never replaced without a yes. */
  const offer = (title: string, make: () => Run) => {
    // The first tap moved the page under the finger: the rest of a double tap changes nothing.
    if (swap && tappedAt.current - asked.current <= 500) return;
    // Continue resumes the saved round. Extra study starts from the current place and progress.
    if (run?.title === title && title !== MORE) return go("test");
    if (!run?.items.some((x) => x.pick !== null)) return begin(make());
    asked.current = handledAt.current;
    setSwap({ title, make });
  };
  const start = (title: string, ids: string[]) => {
    // An open mock test has answers that are saved nowhere else: never replace it.
    if (run?.mode === "mock") return goOn.current?.focus();
    offer(title, () => ({ mode: "practice", title, items: ids.map((id) => makeItem(id)), at: 0, ends: 0 }));
  };
  const mock = () => {
    if (run?.mode === "mock") return go("test");
    offer("Mock test", () => ({
      mode: "mock",
      title: "Mock test",
      items: mockTest(progress).map((id) => makeItem(id)),
      at: 0,
      ends: now() + EXAM.minutes * 60_000,
    }));
  };
  const more = () => start(MORE, nextStudy(progress));
  const guesses = {
    cards: progress.cards,
    mark: (id: string, on: boolean) => mark(id, on, now()),
  };
  const finish = useCallback(
    (requested: Run) => {
      if (!open.current.run) return; // already finished
      let r = requested;
      let accessible = true;
      if (r.mode === "mock") {
        // A storage event can arrive after the timeout. Respect deletion and newer picks.
        const saved = runSaved ? read(RUN_KEY) : r;
        accessible = saved !== undefined;
        const current = cleanRun(saved);
        if (accessible && (!current || !sameRound(current, r))) return close();
        if (current && (current.revision ?? 0) > (r.revision ?? 0)) r = { ...current, timedOut: r.timedOut };
        const at = Math.min(now(), r.ends);
        if (accessible) change((p) => gradeMock(p, r, at));
      }
      const result = { ...r, finishedAt: r.mode === "mock" ? Math.min(now(), r.ends) : now() };
      countRound(r.mode);
      // No room for the review: still remove the open round, or it would count again.
      setRunSaved(accessible && (write(RUN_KEY, { done: result }) || write(RUN_KEY, null)));
      setRunState(null);
      setDone(result);
      open.current = { run: null, done: result };
      replace("result");
    },
    [change, now, replace, close, runSaved],
  );
  // Today shows counts. Draw the actual questions when the learner starts a new round.
  const day = localDay(now());
  // biome-ignore lint/correctness/useExhaustiveDependencies: now is a clock; its day is what counts
  const work = useMemo(() => today(progress, now()), [progress, day]);
  // A page left open past midnight: look at the clock again when the learner comes back.
  const [, look] = useState(0);
  useEffect(() => {
    const on = () => look((n) => n + 1);
    window.addEventListener("focus", on);
    document.addEventListener("visibilitychange", on);
    return () => {
      window.removeEventListener("focus", on);
      document.removeEventListener("visibilitychange", on);
    };
  }, []);

  // The card of an open test says when its time is up.
  const ends = run?.mode === "mock" ? run.ends : 0;
  useEffect(() => {
    if (!ends) return;
    const id = setTimeout(() => look((n) => n + 1), Math.max(0, ends - now()) + 50);
    return () => clearTimeout(id);
  }, [ends, now]);
  const stop = () => {
    open.current = { ...open.current, run: null };
    setRun(null);
    if (route === "test") leave("today");
  };
  const tick = (id: string, on: boolean) =>
    change((p) => ({ ...p, ticks: { ...p.ticks, [id]: { on, t: stamp(now(), p.ticks[id]) } } }));
  const receive = (text: string, file = false) => {
    const data = unpack(text);
    if (!data)
      return file
        ? "This is not a paperbeaver progress file."
        : "No Paperbeaver session found. Copy again on your other device, then paste here right away or add a file.";
    const added = "Added. Your progress from both devices is here now.";
    const failed = "Could not save the session. Check browser storage and try again.";
    const kept = "Progress merged. Kept the newer round on this device.";
    const local = run ?? done;
    const previous = read(RUN_KEY);
    // Do not overwrite a change whose storage event has not arrived yet.
    if (runSaved && JSON.stringify(previous) !== JSON.stringify(run ?? (done && { done })))
      return "The round changed in another tab. Reload this page and try again.";
    if (!data.round && local?.mode === "mock") {
      // A later study round can leave just the score. Its answers cannot be reconstructed.
      const mark = data.progress.mocks.find((m) => m.round === (local.id ?? local.ends));
      const difference = (mark?.revision ?? 0) - (local.revision ?? 0);
      if (mark && (difference > 0 || (difference === 0 && (run || mark.at < (local.finishedAt ?? local.ends))))) {
        if (!write(RUN_KEY, null)) return failed;
        if (!add(data.progress)) {
          setRunSaved(write(RUN_KEY, previous));
          return failed;
        }
        close();
        return "This mock was already scored. See Your last mock tests on Today.";
      }
    }
    if (run?.mode === "mock") {
      const round = run.id ?? run.ends;
      const score = data.progress.mocks.find((m) => m.round === round);
      if (score && (score.revision ?? 0) < (run.revision ?? 0)) {
        // After zero, establish the winning grade before merging any practice that came later.
        data.progress =
          run.ends <= now()
            ? merge(gradeMock(progress, run, run.ends), data.progress)
            : withoutMock(data.progress, round);
      }
    }
    if (!data.round) return add(data.progress) ? added : failed;
    let { run: next, finished } = data.round;
    if (next.mode === "mock" && next.ends > now() + EXAM.minutes * 60_000)
      return "Check the date and time on both devices, then copy again. A mock cannot have more than 45 minutes left.";
    const same = local && sameRound(local, next);
    if (run && !same) return "Finish or stop the open round here first. Then paste or add the file again.";
    // Compare open revisions before an expired copy can generate a second grade.
    if (same && run && (run.revision ?? 0) > (next.revision ?? 0)) return add(data.progress) ? kept : failed;
    const scored = next.mode === "mock" ? progress.mocks.find((m) => m.round === (next.id ?? next.ends)) : undefined;
    // A newer copy can arrive after the abandoned copy timed out. Grade against the
    // incoming history so the stale attempt cannot count twice.
    if (
      !finished &&
      next.mode === "mock" &&
      next.ends <= now() &&
      (!scored || (next.revision ?? 0) > (scored.revision ?? 0))
    ) {
      next = { ...next, timedOut: true, finishedAt: next.ends };
      finished = true;
      data.progress = gradeMock(data.progress, next, next.ends);
    }
    const olderReview = done && finished && !same && (done.finishedAt ?? 0) > (next.finishedAt ?? 0);
    // A tied score merge keeps the local grade. Keep its matching review too.
    const finishedAt = next.finishedAt ?? next.ends;
    const tied = scored && (scored.revision ?? 0) === (next.revision ?? 0);
    const olderMock =
      scored &&
      ((scored.revision ?? 0) > (next.revision ?? 0) ||
        (tied && scored.at < finishedAt) ||
        (tied && scored.at === finishedAt && ((same && done) || scored.right !== score(next.items))));
    if (
      olderMock ||
      olderReview ||
      (!finished && (scored || (same && done))) ||
      (same && done && (done.revision ?? 0) > (next.revision ?? 0))
    ) {
      return add(data.progress) ? kept : failed;
    }
    if (!write(RUN_KEY, finished ? { done: next } : next)) return failed;
    if (!add(data.progress)) {
      setRunSaved(write(RUN_KEY, previous));
      return failed;
    }
    setRunSaved(true);
    open.current = { run: finished ? null : next, done: finished ? next : null };
    setRunState(open.current.run);
    setDone(open.current.done);
    const to = finished ? "result" : "test";
    if (route === "today") go(to);
    else replace(to);
    return added;
  };
  const sync = useSync({ progress, run, done, day, erased, receive });
  const guide = guideOf(route);
  const body =
    route === "test" && run ? (
      <Session
        run={run}
        guesses={guesses}
        now={now}
        change={setRun}
        answered={(x) => change((p) => answer(p, x.id, isRight(x), now(), x))}
        finish={finish}
        stop={stop}
      />
    ) : route === "result" && done ? (
      <Result
        run={done}
        guesses={guesses}
        left={unseen(progress).length}
        more={more}
        home={() => go("today")}
        again={mock}
        sync={sync}
      />
    ) : route === "practice" ? (
      <Practice progress={progress} start={(t, ids) => start(t, shuffle(ids))} />
    ) : route === "test-day" ? (
      <TestDay progress={progress} tick={tick} />
    ) : route === "paperwork" || guide ? (
      <Paperwork progress={progress} open={guide} go={go} all={() => leave("paperwork", true)} tick={tick} />
    ) : (
      <Today
        progress={progress}
        work={work}
        now={now()}
        study={() => {
          const { review, fresh } = today(progress, now());
          start("Today’s questions", [...review, ...fresh]);
        }}
        mock={mock}
        more={more}
        repeat={() => start("Missed questions", shuffle(missed(progress)))}
        plan={(s, t) => change((p) => ({ ...p, plan: { start: s, test: t, t: stamp(now(), p.plan) } }))}
        live={(id) => change((p) => ({ ...p, place: { id, t: stamp(now(), p.place) } }))}
      />
    );
  const testing = route === "test" && run !== null;
  const over = run?.mode === "mock" && now() >= run.ends;
  return (
    <MotionConfig reducedMotion="user">
      {/* Only the motion this app uses: no layout or drag code in the page. `strict` refuses `motion.*`. */}
      <LazyMotion features={domAnimation} strict>
        <div className={testing ? "app busy" : "app"}>
          {!testing && (
            <nav aria-label="Views">
              {(Object.keys(VIEWS) as View[]).map((v) => (
                <Go key={v} to={v} go={go} aria-current={viewOf(route) === v ? "page" : undefined}>
                  {VIEWS[v]}
                </Go>
              ))}
            </nav>
          )}
          {(saved === "off" || ((run || done) && !runSaved)) && <p className="notice">{SAVED.off}</p>}
          {run && !testing && swap && (
            <div className="ask" role="alertdialog" aria-labelledby="swap-title">
              <p id="swap-title">
                <b>{run.title}</b> is still open. Close it and start{" "}
                {swap.title === run.title ? "a new round" : <b>{swap.title}</b>}? The answers you gave stay saved.
              </p>
              <div className="row">
                <Button
                  ref={keep}
                  kind="main"
                  onClick={(e) => {
                    // Not within a double tap on the topic, as below.
                    if (tapTime(e) - asked.current <= 500) return;
                    setSwap(null);
                    tapped.current?.focus({ preventScroll: true });
                    tapped.current?.scrollIntoView?.({ block: "nearest" });
                  }}
                >
                  Keep it open
                </Button>
                {/* Not within a double tap on the topic: the page has just moved under the finger. */}
                <Button kind="quiet" onClick={(e) => tapTime(e) - asked.current > 500 && begin(swap.make())}>
                  Start the new round
                </Button>
              </div>
            </div>
          )}
          {run && !testing && !swap && (
            <div className="card row open-round">
              <p className="grow">
                {over ? (
                  <>
                    The time is up for your <b>mock test</b>.
                  </>
                ) : (
                  <>
                    <b>{run.title}</b> is still open, at question {run.at + 1} of {run.items.length}.
                    {run.mode === "mock" &&
                      " Its clock keeps running. Finish or stop it before you start another round."}
                  </>
                )}
              </p>
              <Button ref={goOn} kind="main" onClick={() => go("test")}>
                {over ? "See the score" : "Continue"}
              </Button>
              {run.mode === "practice" && (
                <Button kind="quiet" onClick={stop}>
                  Close it
                </Button>
              )}
            </div>
          )}
          {/* Remembers the tapped button: Safari does not focus one on a click. */}
          <main tabIndex={-1} onClickCapture={tap}>
            {body}
            {(route === "today" || testing) && sync}
          </main>
          {testing && <p className="small">Private: your answers stay in this browser unless you copy them.</p>}
          {!testing && (
            <footer className="small">
              <YourData saved={SAVED[saved]} erase={erase} />
              <p>
                A free practice app. It is not from the Government of Canada, and it is not legal advice. Your
                invitation and{" "}
                <Out href="https://www.canada.ca/en/services/immigration-citizenship.html">canada.ca</Out> are always
                right. Quotes are copied from Discover Canada by Immigration, Refugees and Citizenship Canada, without
                its endorsement.
              </p>
            </footer>
          )}
        </div>
      </LazyMotion>
    </MotionConfig>
  );
}
