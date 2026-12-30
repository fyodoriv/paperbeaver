import { friendly, type Progress } from "../exam/core";
import { Bar, Copy, Go, Out } from "../ui/kit";
import data from "./guides.json";

export const GUIDES = data.guides;
export const ACTIONS = data.actions;
type Guide = (typeof GUIDES)[number];
type Item = Guide["steps"][number]["items"][number];
const tickId = (g: Guide, i: Item) => `${g.id}/${i.id}`;
/** Who a step is for. A step with no label is for everyone who applies this way. */
const WHO: Record<string, string> = {
  "age-18-54": "If you are 18 to 54",
  "if-applicable": "If it applies to you",
  police: "If it applies to you",
};
/** The learner says how they apply. A guess from the ticks is wrong: a tick can mean "not for me". */
const paperId = (g: Guide) => `${g.id}/way-paper`;
const hasWays = (g: Guide) => g.steps.some((s) => s.items.some((i) => i.when === "paper"));
/** The steps of the way to apply that the learner chose; online when they did not say. */
const stepsFor = (g: Guide, p: Progress) => {
  const other = p.ticks[paperId(g)]?.on ? "online" : "paper";
  return g.steps
    .map((s) => ({ ...s, items: s.items.filter((i) => i.when !== other) }))
    .filter((s) => s.items.length > 0);
};
const counted = (g: Guide, p: Progress) => stepsFor(g, p).flatMap((s) => s.items);

function Head({ g, p }: { g: Guide; p: Progress }) {
  const all = counted(g, p);
  const done = all.filter((i) => p.ticks[tickId(g, i)]?.on);
  const next = all.find((i) => !p.ticks[tickId(g, i)]?.on);
  return (
    <div className="card">
      <h2>{next ? `Next: ${next.title}` : "Every step is done"}</h2>
      <Bar label={`${g.title}: steps done`} value={done.length} max={all.length} />
      <p className="small">
        {done.length} of {all.length} steps done
      </p>
    </div>
  );
}

export function Paperwork({
  progress: p,
  open,
  go,
  all: toAll,
  tick,
}: {
  progress: Progress;
  open: string | null;
  go: (r: `paperwork/${string}`) => void;
  /** Back to the list. */
  all: () => void;
  tick: (id: string, on: boolean) => void;
}) {
  const g = GUIDES.find((x) => x.id === open);
  if (g)
    return (
      <section>
        <Go to="paperwork" go={toAll}>
          All paperwork
        </Go>
        <h1>{g.title}</h1>
        {g.summary !== g.title && <p>{g.summary}</p>}
        <Head g={g} p={p} />
        <p className="small">
          Tick a step when it is done, or when it does not apply to you. This page never asks for your documents, dates
          or ID numbers.
        </p>
        {hasWays(g) && (
          <div className="places">
            <label>
              <input
                id="way-paper"
                type="checkbox"
                checked={p.ticks[paperId(g)]?.on ?? false}
                onChange={(e) => tick(paperId(g), e.target.checked)}
              />
              I apply on paper, not online
            </label>
          </div>
        )}
        {stepsFor(g, p).map((s) => (
          <div key={s.id}>
            <h2>{s.title}</h2>
            {s.items.map((i) => (
              <div key={i.id} className="step">
                <label className="box">
                  <input
                    id={`step-${i.id}`}
                    type="checkbox"
                    aria-label={`Done: ${i.title}`}
                    checked={p.ticks[tickId(g, i)]?.on ?? false}
                    onChange={(e) => tick(tickId(g, i), e.target.checked)}
                  />
                </label>
                <details>
                  <summary>
                    <span className="grow">
                      {i.title}
                      {i.when && WHO[i.when] && <span className="small"> {WHO[i.when]}</span>}
                    </span>
                  </summary>
                  <p>{i.how}</p>
                  {i.sources.map((x) => (
                    <p key={x.url} className="small">
                      <Out href={x.url}>{x.title}</Out>, checked {friendly(x.checked)}
                    </p>
                  ))}
                </details>
              </div>
            ))}
          </div>
        ))}
      </section>
    );
  return (
    <section>
      <h1>Paperwork, step by step</h1>
      <p>Each checklist says what to do, what to have ready, and which official page says so.</p>
      <ul className="topics">
        {GUIDES.map((x) => {
          const all = counted(x, p);
          const done = all.filter((i) => p.ticks[tickId(x, i)]?.on).length;
          return (
            <li key={x.id}>
              <Go kind="option" to={`paperwork/${x.id}`} go={go}>
                <span className="grow">
                  <b>{x.title}</b>
                  {x.summary !== x.title && <span className="small">{x.summary}</span>}
                  <Bar label={`${x.title}: steps done`} value={done} max={all.length} />
                </span>
                <span className="small">
                  {done} of {all.length}
                </span>
              </Go>
            </li>
          );
        })}
      </ul>
      <h2>Keep dates and documents too</h2>
      <p>
        The free Mac version of paperbeaver also seals your dates, trips and scans on your own Mac, and works with an AI
        agent. <Out href="https://github.com/fyodoriv/paperbeaver#readme">How to install it</Out>
      </p>
      <details>
        <summary>
          <span className="grow">Commands of the Mac version</span>
        </summary>
        <ul className="actions">
          {ACTIONS.map((a) => (
            <li key={a.name}>
              <span className="grow">
                {a.what}
                {a.runs === "terminal" && <span className="small">Only you, in Terminal</span>}
              </span>
              <Copy text={a.command} label={`Copy the command: ${a.what}`} />
            </li>
          ))}
        </ul>
      </details>
    </section>
  );
}
