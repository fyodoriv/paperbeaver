import { Bar, Button } from "../ui/kit";
import { bank, missed, type Progress, TOPIC_IDS, TOPICS, type Topic } from "./core";

export function Practice({
  progress: p,
  start,
}: {
  progress: Progress;
  start: (title: string, ids: string[]) => void;
}) {
  const wrong = missed(p);
  const topic = (t: Topic) => {
    const all = bank(p)
      .filter((q) => q.topic === t)
      .map((q) => q.id);
    return { t, all, known: all.filter((id) => p.cards[id]?.last).length };
  };
  return (
    <section>
      <h1>Practice a topic</h1>
      <p>You see the right answer, the reason and the guide’s own words after each question.</p>
      {wrong.length > 0 && (
        <div className="card row">
          <p className="grow">
            <b>{wrong.length} missed.</b> A question leaves this list when you get it right.
          </p>
          <Button kind="main" onClick={() => start("Missed questions", wrong)}>
            Repeat missed questions
          </Button>
        </div>
      )}
      <ul className="topics">
        {TOPIC_IDS.map(topic).map(({ t, all, known }) => (
          <li key={t}>
            <Button kind="option" onClick={() => start(TOPICS[t], all)}>
              <span className="grow">
                <b>{TOPICS[t]}</b>
                <Bar label={`${TOPICS[t]}: right the last time`} value={known} max={all.length} />
              </span>
              <span className="small">
                {known} of {all.length} right
              </span>
            </Button>
          </li>
        ))}
      </ul>
    </section>
  );
}
