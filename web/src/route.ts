/**
 * Where the learner is. The address after # is the only owner of it, so Back, Forward, reload,
 * a bookmark and a shared link all open the same page. `test` and `result` need a running or
 * finished round in memory; without one they fall back to Today.
 */
import { useCallback, useEffect, useRef, useState } from "react";
import { GUIDES } from "./paperwork/Paperwork";

export const VIEWS = { today: "Today", practice: "Practice", "test-day": "Test day", paperwork: "Paperwork" } as const;
export type View = keyof typeof VIEWS;
export type Route = View | "test" | "result" | `paperwork/${string}`;

const CHECKLIST = "paperwork/";
export const guideOf = (r: Route) => (r.startsWith(CHECKLIST) ? r.slice(CHECKLIST.length) : null);
/** The tab of the bar that a route belongs to, or null during a test. */
export const viewOf = (r: Route): View | null =>
  guideOf(r) ? "paperwork" : r === "test" ? null : r === "result" ? "today" : (r as View);

/** An unknown address opens the nearest page that exists. */
export function parse(hash: string): Route {
  const h = hash.replace(/^#/, "");
  if (Object.hasOwn(VIEWS, h) || h === "test" || h === "result") return h as Route;
  if (h.startsWith(CHECKLIST)) return GUIDES.some((g) => g.id === guideOf(h as Route)) ? (h as Route) : "paperwork";
  return "today";
}

const NAME = document.title;
export const titleOf = (r: Route, run?: string) => {
  const own = guideOf(r) ? GUIDES.find((g) => g.id === guideOf(r))?.title : r === "result" ? "Your score" : null;
  const text = own ?? (r === "test" ? run : r === "today" ? null : VIEWS[r as View]);
  return text ? `${text} · paperbeaver` : NAME;
};

/** `allowed` turns a route that cannot open now into one that can. */
export function useRoute(allowed: (r: Route) => Route) {
  const ask = useRef(allowed);
  ask.current = allowed;
  /** Reads the address and corrects it in place, so Back never meets a dead entry twice. */
  const readAddress = useCallback(() => {
    const r = ask.current(parse(location.hash));
    if (location.hash && location.hash !== `#${r}`) history.replaceState(history.state, "", `#${r}`);
    return r;
  }, []);
  const [route, setRoute] = useState<Route>(readAddress);
  const here = useRef(route);
  const tops = useRef(new Map<Route, number>());
  const popped = useRef(false);

  const move = useCallback((r: Route, isPop: boolean) => {
    if (r === here.current) return;
    tops.current.set(here.current, window.scrollY);
    popped.current = isPop;
    here.current = r;
    setRoute(r);
  }, []);
  const go = useCallback(
    (r: Route) => {
      if (r === here.current) return window.scrollTo?.(0, 0);
      history.pushState({ from: here.current }, "", `#${r}`);
      move(r, false);
    },
    [move],
  );
  const replace = useCallback(
    (r: Route) => {
      history.replaceState(history.state, "", `#${r}`);
      move(r, false);
    },
    [move],
  );
  /** Returns to the page this one was opened from. Opened directly: goes to `parent`. */
  const leave = useCallback(
    (parent: Route, only = false) => {
      const from = history.state?.from as Route | undefined;
      // Opened by its address: there is no page behind a round to return to.
      if (!from && here.current === "test") return replace(parent);
      if (!from || (only && from !== parent)) return go(parent);
      move(ask.current(from), true);
      history.back();
    },
    [go, move, replace],
  );

  useEffect(() => {
    history.scrollRestoration = "manual";
    const on = () => {
      // A fragment opened from the address bar can reset this entry to automatic in WebKit.
      if (history.scrollRestoration !== "manual") history.scrollRestoration = "manual";
      move(readAddress(), true);
    };
    // popstate: Back and Forward. hashchange: an address typed by hand.
    window.addEventListener("popstate", on);
    window.addEventListener("hashchange", on);
    return () => {
      window.removeEventListener("popstate", on);
      window.removeEventListener("hashchange", on);
    };
  }, [move, readAddress]);

  const first = useRef(true);
  // A new page starts at its top, or where the learner left it. The focus moves with it.
  useEffect(() => {
    if (first.current) {
      first.current = false;
      return;
    }
    // A saved offset from an explanation can hide the question when Forward reopens a round.
    window.scrollTo?.(0, popped.current && route !== "test" ? (tops.current.get(route) ?? 0) : 0);
    const main = document.querySelector("main");
    if (main && !main.contains(document.activeElement)) main.focus({ preventScroll: true });
  }, [route]);

  return { route, go, replace, leave };
}
