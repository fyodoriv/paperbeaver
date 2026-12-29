/**
 * Where practice progress lives. Always in this browser (localStorage). When the page runs as
 * the owner's private claude.ai page, also in that page's store under their own user id, so a
 * phone and a Mac share it. No paperwork data, no name and no number is ever written here.
 */
import { useCallback, useEffect, useRef, useState } from "react";
import { type Progress, clean, merge, pack } from "./exam/core";

const KEY = "loonleaf-progress";
const SAVE_AFTER_MS = 1500;

export function read(key: string): unknown {
  try {
    return JSON.parse(localStorage.getItem(key) ?? "null");
  } catch {
    return null;
  }
}
/** False when the browser blocks storage (a private window): the app then says so. */
export function write(key: string, value: unknown): boolean {
  try {
    if (value === null) localStorage.removeItem(key);
    else localStorage.setItem(key, JSON.stringify(value));
    return true;
  } catch {
    return false;
  }
}

interface Snap {
  exists: boolean;
  data(): { body?: string } | undefined;
  metadata?: { fromCache?: boolean };
}
interface Doc {
  set(value: { body: string }): Promise<unknown>;
  onSnapshot(next: (s: Snap) => void, fail: (e: unknown) => void): () => void;
}
interface Claude {
  use(name: "db"): Promise<{ doc(path: string): Doc } | null>;
  use(name: "user"): Promise<{ id(): Promise<string | null> } | null>;
}
declare global {
  interface Window {
    claude?: Claude;
  }
}

export type Saved = "browser" | "devices" | "off";

export function useProgress() {
  const [progress, setProgress] = useState<Progress>(() => clean(read(KEY)));
  const [saved, setSaved] = useState<Saved>("browser");
  const latest = useRef(progress);
  const doc = useRef<Doc | null>(null);
  /** The body the page's store holds, once it has answered. Nothing is sent before that. */
  const stored = useRef<string | null>(null);

  const put = useCallback((change: Progress) => {
    // Another tab may have saved since this one read: keep its answers too.
    const next = merge(change, clean(read(KEY)));
    latest.current = next;
    // One fixed order, so two tabs with the same progress write the same text.
    if (!write(KEY, JSON.parse(pack(next)))) setSaved((s) => (s === "devices" ? s : "off"));
    setProgress(next);
  }, []);
  const change = useCallback((f: (p: Progress) => Progress) => put(f(latest.current)), [put]);

  useEffect(() => {
    const on = (e: StorageEvent) => {
      if (e.key !== KEY) return;
      const both = merge(latest.current, clean(read(KEY)));
      if (pack(both) !== pack(latest.current)) put(both);
    };
    window.addEventListener("storage", on);
    return () => window.removeEventListener("storage", on);
  }, [put]);

  useEffect(() => {
    let stop = () => {};
    let gone = false;
    (async () => {
      const [db, user] = await Promise.all([window.claude?.use("db"), window.claude?.use("user")]);
      const id = db && user ? await user.id() : null;
      if (!db || !id || gone) return;
      const d = db.doc(`data/users/${id}/progress`);
      stop = d.onSnapshot(
        (s) => {
          if (s.metadata?.fromCache) return;
          const body = s.exists ? (s.data()?.body ?? "") : "";
          stored.current = body;
          doc.current = d;
          setSaved("devices");
          let there: unknown = null;
          try {
            there = JSON.parse(body || "null");
          } catch {
            // A broken record counts as empty; this device's copy replaces it.
          }
          const both = merge(latest.current, clean(there));
          if (pack(both) !== pack(latest.current)) put(both);
          else setProgress((p) => ({ ...p })); // run the save effect once
        },
        () => {
          doc.current = null;
          setSaved("browser");
        },
      );
    })().catch(() => {});
    return () => {
      gone = true;
      stop();
    };
  }, [put]);

  useEffect(() => {
    const id = setTimeout(() => {
      const body = pack(progress);
      if (!doc.current || stored.current === body) return;
      stored.current = body;
      doc.current.set({ body }).catch(() => {
        stored.current = null; // try again with the next change
        setSaved("browser");
      });
    }, SAVE_AFTER_MS);
    return () => clearTimeout(id);
  }, [progress]);

  return { progress, change, saved };
}
