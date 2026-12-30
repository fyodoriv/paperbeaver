/**
 * Where progress lives: in this browser only (localStorage). None of it is sent anywhere. A file
 * that the learner saves and opens moves it to another device. It holds practice results, two
 * dates, a place from a list of three, and ticks: never a name, an ID number or a document.
 */
import { useCallback, useEffect, useRef, useState } from "react";
import { clean, EMPTY, markGuess, merge, type Progress, pack } from "./exam/core";

const KEY = "paperbeaver-progress";

export function read(key: string): unknown {
  try {
    return JSON.parse(localStorage.getItem(key) ?? "null");
  } catch {
    return null;
  }
}
/** False when the browser blocks storage: the app then says so. */
export function write(key: string, value: unknown): boolean {
  try {
    if (value === null) localStorage.removeItem(key);
    else localStorage.setItem(key, JSON.stringify(value));
    return true;
  } catch {
    return false;
  }
}

export type Saved = "browser" | "off";
/** Tries one write and removes it, so the first page can warn before anything is lost. */
export const works = () => write("paperbeaver-check", 1) && write("paperbeaver-check", null);

export function useProgress() {
  const [progress, setProgress] = useState<Progress>(() => clean(read(KEY)));
  const [saved, setSaved] = useState<Saved>(() => (works() ? "browser" : "off"));
  const latest = useRef(progress);
  /** Goes up each time the progress is deleted, here or in another tab. */
  const [erased, setErased] = useState(0);

  const put = useCallback((change: Progress) => {
    // Another tab may have saved since this one read: keep its answers too.
    const next = merge(change, clean(read(KEY)));
    latest.current = next;
    // One fixed order, so two tabs with the same progress write the same text.
    if (!write(KEY, JSON.parse(pack(next)))) setSaved("off");
    setProgress(next);
  }, []);
  const change = useCallback((f: (p: Progress) => Progress) => put(f(latest.current)), [put]);

  /** A different tab may have saved a later attempt before its storage event arrives. */
  const mark = (id: string, on: boolean, now: number) => {
    const current = merge(clean(read(KEY)), latest.current);
    const attempt = progress.cards[id]?.attempt;
    put(attempt !== undefined && current.cards[id]?.attempt === attempt ? markGuess(current, id, on, now) : current);
  };

  /** Deletes the progress. Without this reset, the next save would write it all back. */
  const erase = useCallback(() => {
    write(KEY, null);
    latest.current = EMPTY;
    setProgress(EMPTY);
    setErased((n) => n + 1);
  }, []);

  useEffect(() => {
    const on = (e: StorageEvent) => {
      if (e.key !== KEY && e.key !== null) return;
      // Deleted in another tab: this tab must not bring it back.
      if (e.newValue === null) return erase();
      const both = merge(latest.current, clean(read(KEY)));
      if (pack(both) !== pack(latest.current)) put(both);
    };
    window.addEventListener("storage", on);
    return () => window.removeEventListener("storage", on);
  }, [put, erase]);

  /** Adds progress from a saved file. False when the text is not a paperbeaver file. */
  const load = useCallback(
    (text: string) => {
      let raw: unknown = null;
      try {
        raw = JSON.parse(text);
      } catch {
        return false;
      }
      if (typeof raw !== "object" || raw === null || (raw as Progress).v !== 1) return false;
      put(merge(latest.current, clean(raw)));
      return true;
    },
    [put],
  );

  return { progress, change, mark, saved, load, erase, erased };
}
