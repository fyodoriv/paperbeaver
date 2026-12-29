import { friendly } from "../exam/core";
import { Button, Copy, Out } from "../ui/kit";
import data from "./guides.json";

export const GUIDES = data.guides;
export const ACTIONS = data.actions;
const steps = (n: number) => `${n} ${n === 1 ? "step" : "steps"}`;

export function Guides({ open, show }: { open: string | null; show: (id: string | null) => void }) {
  const g = GUIDES.find((x) => x.id === open);
  if (g)
    return (
      <section>
        <Button kind="quiet" onClick={() => show(null)}>
          All guides
        </Button>
        <h1>{g.title}</h1>
        {g.summary !== g.title && <p>{g.summary}</p>}
        <p className="small">
          This page shows the public steps only. Your own dates and progress stay sealed on your Mac. Ask Claude “show
          my {g.title} progress”.
        </p>
        {g.steps.map((s) => (
          <div key={s.id}>
            <h2>{s.title}</h2>
            {s.items.map((i) => (
              <details key={i.id}>
                <summary>
                  <span className="grow">{i.title}</span>
                  {i.owner_only && <span className="small">Only you can do this</span>}
                </summary>
                <p>{i.how}</p>
                {i.sources.map((x) => (
                  <p key={x.url} className="small">
                    <Out href={x.url}>{x.title}</Out>, checked {friendly(x.checked)}
                  </p>
                ))}
              </details>
            ))}
          </div>
        ))}
      </section>
    );
  return (
    <section>
      <h1>Paperwork guides</h1>
      <p>Each guide lists the steps, what to have ready, and the official page behind each fact.</p>
      <ul className="topics">
        {GUIDES.map((x) => (
          <li key={x.id}>
            <Button kind="option" onClick={() => show(x.id)}>
              <span className="grow">
                <b>{x.title}</b>
                {x.summary !== x.title && <span className="small">{x.summary}</span>}
              </span>
              <span className="small">{steps(x.steps.reduce((n, s) => n + s.items.length, 0))}</span>
            </Button>
          </li>
        ))}
      </ul>
      <h2>What Claude can do for you</h2>
      <p>
        Ask in your own words, or use the command in the loonleaf folder. These run on your Mac and not on this page,
        because the page must never hold your private papers.
      </p>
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
    </section>
  );
}
