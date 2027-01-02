import { useRef, useState } from "react";
import { Button } from "../ui/kit";
import { clean, EXAM, type Progress, question } from "./core";
import { cleanRun, type Run } from "./Session";

interface Round {
  run: Run;
  finished: boolean;
}

/** A v1 progress file with an optional round. Older versions can still read the progress. */
export function unpack(text: string): { progress: Progress; round?: Round } | null {
  let data: Progress & { round?: Round };
  try {
    data = JSON.parse(text);
  } catch {
    return null;
  }
  if (data?.v !== 1 || !data.cards || typeof data.cards !== "object" || !Array.isArray(data.mocks)) return null;
  const progress = clean(data);
  if (data.round === undefined) return { progress };
  const r = cleanRun(data.round?.run);
  const finished = data.round?.finished;
  if (
    !r ||
    typeof finished !== "boolean" ||
    typeof r.title !== "string" ||
    r.title.length > 120 ||
    (r.id !== undefined && !Number.isFinite(r.id)) ||
    (r.revision !== undefined && (!Number.isSafeInteger(r.revision) || r.revision < 0))
  )
    return null;
  if (r.mode === "mock") {
    if (
      r.items.length !== EXAM.questions ||
      new Set(r.items.map((x) => x.id)).size !== EXAM.questions ||
      !Number.isSafeInteger(r.ends) ||
      r.ends <= 0
    )
      return null;
  } else if (r.ends !== 0 || r.items.some((x, i) => (i < r.at && x.pick === null) || (i > r.at && x.pick !== null)))
    return null;
  const items = [];
  for (const { id, options, pick, attempt, guessed, flagged } of r.items) {
    const q = question(id);
    if (
      !q ||
      options.length !== q.answers.length ||
      !q.answers.every((a) => options.includes(a)) ||
      (pick !== null && !options.includes(pick)) ||
      (attempt !== undefined && !Number.isFinite(attempt)) ||
      (guessed !== undefined && typeof guessed !== "boolean") ||
      (flagged !== undefined && typeof flagged !== "boolean")
    )
      return null;
    items.push({ id, options, pick, attempt, guessed, flagged });
  }
  const { id, revision, mode, title, at, ends, finishedAt } = r;
  return {
    progress,
    round: {
      finished,
      run: {
        id,
        revision,
        mode,
        title,
        items,
        at,
        ends,
        ...(finished && Number.isSafeInteger(finishedAt) && { finishedAt }),
        ...(finished && r.timedOut === true && { timedOut: true }),
      },
    },
  };
}

/** For an older round without an id, compare the shuffled questions and choices. */
export function sameRound(a: Run, b: Run) {
  return (
    a.id === b.id &&
    a.mode === b.mode &&
    a.ends === b.ends &&
    a.items
      .slice(0, b.items.length)
      .every((x, i) => x.id === b.items[i].id && x.options.every((o, j) => o === b.items[i].options[j]))
  );
}

/** State belongs to the page. A timeout may move the controls while Safari is asking to paste. */
export function useSync({
  progress,
  run,
  done,
  day,
  erased,
  receive,
}: {
  progress: Progress;
  run: Run | null;
  done: Run | null;
  day: string;
  erased: number;
  receive: (text: string, file?: boolean) => string;
}) {
  const [said, setSaid] = useState("");
  const copied = useRef<{ progress: Progress; round: Run | null } | null>(null);
  const [busy, setBusy] = useState(false);
  const [manual, setManual] = useState(false);
  // The clock or another tab can change a round while Safari asks for permission.
  const latest = useRef({ receive, erased });
  latest.current = { receive, erased };
  const snapshot = () =>
    JSON.stringify({
      ...progress,
      round: run || done ? { run: run ?? done, finished: !run } : undefined,
    });
  const transfer = async (action: "copy" | "paste" | File) => {
    copied.current = null;
    setBusy(true);
    setManual(false);
    try {
      if (action === "copy") {
        await navigator.clipboard.writeText(snapshot());
        copied.current = { progress, round: run ?? done };
        setSaid("Copied. Tap Paste session in Paperbeaver on your other device now.");
      } else {
        const text = await (action === "paste" ? navigator.clipboard.readText() : action.text());
        setSaid(
          latest.current.erased === erased
            ? latest.current.receive(text, action !== "paste")
            : "Import cancelled because you deleted your data.",
        );
      }
    } catch {
      setManual(action === "paste");
      setSaid(
        action === "paste"
          ? "Paste into the box below or add a file."
          : action === "copy"
            ? "Could not copy. Save a file instead."
            : "Could not read this file.",
      );
    } finally {
      setBusy(false);
    }
  };
  const save = () => {
    copied.current = null;
    const url = URL.createObjectURL(new Blob([snapshot()], { type: "application/json" }));
    const a = document.createElement("a");
    a.href = url;
    a.download = `paperbeaver-progress-${day}.json`;
    a.click();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
    setSaid("On the other device, open Paperbeaver and add the saved file.");
  };
  const stale = copied.current && (copied.current.progress !== progress || copied.current.round !== (run ?? done));
  return (
    <details>
      <summary>
        <span className="grow">Sync devices</span>
        <span className="small">iPhone, Mac or another device</span>
      </summary>
      <p>
        Copy here, then paste in Paperbeaver on your other device. Repeat each time you switch. Use automatic time on
        both devices. The mock timer keeps running.
      </p>
      <p className="small">
        Includes your round, answers, flags, guesses, scores, dates, place and checklist ticks. Keep the copy private.
      </p>
      <div className="row">
        <Button disabled={busy} onClick={() => transfer("copy")}>
          Copy session
        </Button>
        <Button disabled={busy} onClick={() => transfer("paste")}>
          Paste session
        </Button>
      </div>
      <output className="small">{busy ? "Working…" : stale ? "" : said}</output>
      {manual && (
        <label>
          Paste session here
          <input
            autoComplete="off"
            value=""
            onChange={(e) => {
              e.currentTarget.value = "";
            }}
            onPaste={(e) => {
              e.preventDefault();
              setSaid(receive(e.clipboardData.getData("text/plain")));
            }}
          />
        </label>
      )}
      <p className="small">
        On Apple devices, use the same Apple Account with Wi-Fi, Bluetooth and Handoff on. Or save a file to iCloud
        Drive.
      </p>
      <div className="row">
        <Button onClick={save}>Save my progress as a file</Button>
        <label className="file">
          Add a progress file
          <input
            id="progress-file"
            type="file"
            disabled={busy}
            onChange={(e) => {
              const file = e.target.files?.[0];
              if (file) void transfer(file);
              e.target.value = "";
            }}
          />
        </label>
      </div>
    </details>
  );
}
