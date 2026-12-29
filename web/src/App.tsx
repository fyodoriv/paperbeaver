import { MotionConfig } from "motion/react";
import { useCallback, useEffect, useMemo, useState } from "react";
import { Practice } from "./exam/Practice";
import { Result, type Run, Session, cleanRun, isRight, makeItem, score } from "./exam/Session";
import { TestDay } from "./exam/TestDay";
import { Today } from "./exam/Today";
import { EXAM, answer, localDay, missed, mockTest, shuffle, stamp, today } from "./exam/core";
import { Paperwork } from "./paperwork/Paperwork";
import { read, useProgress, write } from "./store";
import { YourData } from "./ui/YourData";
import { Button, Out } from "./ui/kit";

const VIEWS = { today: "Today", practice: "Practice", "test-day": "Test day", paperwork: "Paperwork" } as const;
type View = keyof typeof VIEWS;
const RUN_KEY = "paperbeaver-run";
const SAVED = {
  browser: "Your answers, dates and ticks are saved only in this browser, on this device.",
  off: "This browser does not save your progress. Use a normal window, not a private one.",
};
const fromHash = (): View => {
  const h = location.hash.slice(1);
  return h in VIEWS ? (h as View) : "today";
};
const realNow = () => Date.now();

export function App({ now = realNow }: { now?: () => number }) {
  const { progress, change, saved, load, erase, erased } = useProgress();
  const [run, setRunState] = useState<Run | null>(() => cleanRun(read(RUN_KEY)));
  const [done, setDone] = useState<Run | null>(null);
  const [view, setView] = useState<View>(fromHash);
  const [guide, setGuide] = useState<string | null>(null);

  const [runSaved, setRunSaved] = useState(true);
  const setRun = useCallback((r: Run | null) => {
    setRunSaved(write(RUN_KEY, r));
    setRunState(r);
  }, []);
  // Deleted: a running test or a result would write its answers back.
  useEffect(() => {
    if (!erased) return;
    setRun(null);
    setDone(null);
  }, [erased, setRun]);
  useEffect(() => {
    const on = () => {
      setView(fromHash());
      setDone(null);
    };
    window.addEventListener("hashchange", on);
    return () => window.removeEventListener("hashchange", on);
  }, []);
  // biome-ignore lint/correctness/useExhaustiveDependencies: a new page starts at its top
  useEffect(() => {
    window.scrollTo?.(0, 0);
  }, [view, guide]);

  const start = (title: string, ids: string[]) => {
    setDone(null);
    setRun({ mode: "practice", title, items: ids.map((id) => makeItem(id)), at: 0, ends: 0 });
  };
  const mock = () => {
    setDone(null);
    setRun({
      mode: "mock",
      title: "Mock test",
      items: mockTest(progress).map((id) => makeItem(id)),
      at: 0,
      ends: now() + EXAM.minutes * 60_000,
    });
  };
  const finish = useCallback(
    (r: Run) => {
      if (r.mode === "mock") {
        const at = now();
        change((p) => {
          // A blank answer says nothing about what the learner knows.
          const picked = r.items.filter((x) => x.pick !== null);
          const next = picked.reduce((q, x) => answer(q, x.id, isRight(x), at), p);
          return { ...next, mocks: [...next.mocks, { at, right: score(r.items), of: r.items.length }].slice(-50) };
        });
      }
      setRun(null);
      setDone(r);
    },
    [change, now, setRun],
  );
  // The new questions are picked at random: keep one pick while the page shows it.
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

  const go = (v: View) => {
    setDone(null);
    setGuide(null);
    if (location.hash.slice(1) !== v) location.hash = v;
    setView(v);
  };
  const tick = (id: string, on: boolean) =>
    change((p) => ({ ...p, ticks: { ...p.ticks, [id]: { on, t: stamp(now(), p.ticks[id]) } } }));
  const body = run ? (
    <Session
      run={run}
      now={now}
      change={setRun}
      answered={(id, right) => change((p) => answer(p, id, right, now()))}
      finish={finish}
      stop={() => setRun(null)}
    />
  ) : done ? (
    <Result run={done} home={() => go("today")} again={mock} />
  ) : view === "practice" ? (
    <Practice progress={progress} start={(t, ids) => start(t, shuffle(ids))} />
  ) : view === "test-day" ? (
    <TestDay progress={progress} tick={tick} />
  ) : view === "paperwork" ? (
    <Paperwork progress={progress} open={guide} show={setGuide} tick={tick} />
  ) : (
    <Today
      progress={progress}
      work={work}
      now={now()}
      study={() => start("Today’s questions", [...work.review, ...work.fresh])}
      mock={mock}
      repeat={() => start("Missed questions", shuffle(missed(progress)))}
      plan={(s, t) => change((p) => ({ ...p, plan: { start: s, test: t, t: stamp(now(), p.plan) } }))}
      live={(id) => change((p) => ({ ...p, place: { id, t: stamp(now(), p.place) } }))}
      load={load}
    />
  );
  return (
    <MotionConfig reducedMotion="user">
      <div className={run ? "app busy" : "app"}>
        {!run && (
          <nav aria-label="Views">
            {(Object.keys(VIEWS) as View[]).map((v) => (
              <Button key={v} kind="quiet" aria-current={view === v ? "page" : undefined} onClick={() => go(v)}>
                {VIEWS[v]}
              </Button>
            ))}
          </nav>
        )}
        {run && !runSaved && <p className="notice">{SAVED.off}</p>}
        <main>{body}</main>
        {!run && (
          <footer className="small">
            <YourData saved={SAVED[saved]} erase={erase} />
            <p>
              A free practice app. It is not from the Government of Canada, and it is not legal advice. Your invitation
              and <Out href="https://www.canada.ca/en/services/immigration-citizenship.html">canada.ca</Out> are always
              right. Quotes are copied from Discover Canada by Immigration, Refugees and Citizenship Canada, without its
              endorsement.
            </p>
          </footer>
        )}
      </div>
    </MotionConfig>
  );
}
