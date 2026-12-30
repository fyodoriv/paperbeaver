import { useState } from "react";
import { Bar, Beaver, Button } from "../ui/kit";
import {
  addDays,
  daysBetween,
  EXAM,
  estimate,
  friendly,
  gaps,
  isDay,
  lastDay,
  localDay,
  missed,
  PLACES,
  type Place,
  type Progress,
  pack,
  passed,
  ready,
  unseen,
  type Today as Work,
} from "./core";
import { Listen } from "./Listen";
import { OfficeGaps } from "./OfficeGaps";
import { StudyProgress } from "./Session";

const plural = (n: number, one: string, many = `${one}s`) => `${n} ${n === 1 ? one : many}`;
const chanceText = (x: number) =>
  x < 0.01 ? "Less than a 1% chance" : `About a ${Math.min(99, Math.round(x * 100))}% chance`;
const inDays = (n: number) => (n === 0 ? "today" : n === 1 ? "tomorrow" : `in ${n} days`);

export function Today({
  progress: p,
  work,
  now,
  study,
  mock,
  more,
  repeat,
  plan,
  live,
  load,
}: {
  progress: Progress;
  work: Work;
  now: number;
  study: () => void;
  mock: () => void;
  more: () => void;
  repeat: () => void;
  plan: (start: string, test: string) => void;
  live: (place: Place) => void;
  load: (text: string) => boolean;
}) {
  const day = localDay(now);
  const e = estimate(p);
  const count = work.review.length + work.fresh.length;
  const newLeft = unseen(p).length;
  const steps = ready(p);
  const uncovered = p.place ? gaps(p.place.id) : [];
  const missing = !p.place
    ? "They include no office holders of your province or territory. Choose where you live above."
    : uncovered.length
      ? `They do not cover the ${uncovered.map((g) => g.name).join(" or the ")} of ${PLACES[p.place.id]}. Look it up before your test.`
      : "";
  const all = steps.every((s) => s.done);
  const wrong = missed(p).length;
  const left = p.plan ? daysBetween(day, p.plan.test) : null;
  const end = p.plan ? lastDay(p.plan.start) : null;
  const title =
    left === null
      ? "Pass the citizenship test"
      : left >= 0
        ? `Your test is ${inDays(left)}`
        : end && end >= day
          ? "Your planned test day has passed"
          : "Your 30-day window has ended";
  return (
    <section>
      <header className="lake">
        <div>
          <h1>{title}</h1>
          <p>
            {EXAM.questions} questions in {EXAM.minutes} minutes. {EXAM.pass} right is a pass.
          </p>
          <p>Private: your answers and dates are never sent anywhere.</p>
          {left !== null && left < 0 && end && (
            <p>
              {end >= day
                ? `Passed? Congratulations. If not, pick a new day below. Your window ends ${friendly(end)}.`
                : "If you have not passed, read your invitation and contact the immigration department (IRCC). You can set new dates below."}
            </p>
          )}
        </div>
        <Beaver />
      </header>

      <div className="two">
        <div className="card">
          <h2>{count ? `Today: ${plural(count, "question")}` : "Today’s questions are done"}</h2>
          {count ? (
            <p>
              {[
                work.review.length ? `${plural(work.review.length, "question")} to review` : "",
                work.fresh.length ? `${work.fresh.length} new` : "",
              ]
                .filter(Boolean)
                .join(" and ")}
              . About {plural(Math.max(1, Math.round(count / 3)), "minute")}.
            </p>
          ) : (
            <StudyProgress left={newLeft} />
          )}
          <div className="row">
            <Button kind="main" onClick={count ? study : more}>
              {count ? "Start today’s questions" : "Keep studying"}
            </Button>
            {work.review.length > 0 && newLeft > 0 && <Button onClick={more}>New questions only</Button>}
            <Button onClick={mock}>Take a mock test</Button>
          </div>
          {wrong > 0 && (
            <Button kind="quiet" onClick={repeat}>
              Repeat {plural(wrong, "missed question")}
            </Button>
          )}
        </div>
        <div className="card">
          <h2>Your estimated score</h2>
          <p className="big">
            {e.score} of {EXAM.questions}
          </p>
          <Bar label="Estimated score" value={e.score} max={EXAM.questions} />
          <p className="small">
            {e.seen === 0
              ? "This is what guessing gives. It grows as you answer."
              : `${chanceText(e.pass)} to pass today. It is an estimate from your answers here, not a promise.`}
          </p>
        </div>
      </div>

      <PlanForm key={`${p.plan?.start}-${p.plan?.test}`} progress={p} day={day} save={plan} />

      <Listen />

      <fieldset className="card">
        <legend>Where do you live?</legend>
        <p className="small">The test can ask who holds office there.</p>
        <div className="places">
          {(Object.keys(PLACES) as Place[]).map((id) => (
            <label key={id}>
              <input
                id={`place-${id}`}
                type="radio"
                name="place"
                checked={p.place?.id === id}
                onChange={() => live(id)}
              />
              <span>{PLACES[id]}</span>
            </label>
          ))}
        </div>
        {p.place && <OfficeGaps id={p.place.id} />}
      </fieldset>

      <div className="readiness">
        <h2>
          {!all
            ? "You are ready when all three are done"
            : missing
              ? "You are ready for the questions in this app"
              : "You are ready for the real test"}
        </h2>
        {all && missing && <p>{missing}</p>}
        <ul className="ready">
          {steps.map((s) => (
            <li key={s.label} className={s.done ? "done" : ""}>
              <span className="tick" aria-hidden="true" />
              <span className="grow">{s.label}</span>
              <b>{s.done ? "Done" : s.now}</b>
            </li>
          ))}
        </ul>
      </div>

      {p.mocks.length > 0 && (
        <>
          <h2>Your last mock tests</h2>
          <ul className="mocks">
            {p.mocks
              .slice(-5)
              .reverse()
              .map((m) => (
                <li key={m.at}>
                  <span>{friendly(localDay(m.at))}</span>
                  <Bar label={`Score on ${friendly(localDay(m.at))}`} value={m.right} max={m.of} />
                  <b className={passed(m.right) ? "good" : "bad"}>
                    {m.right} of {m.of}, {passed(m.right) ? "pass" : "not yet"}
                  </b>
                </li>
              ))}
          </ul>
        </>
      )}
      <Move progress={p} day={day} load={load} />
    </section>
  );
}

/** Progress to another device: a file out, a file in. Both sides are kept. */
function Move({ progress, day, load }: { progress: Progress; day: string; load: (text: string) => boolean }) {
  const [said, setSaid] = useState("");
  const save = () => {
    const url = URL.createObjectURL(new Blob([pack(progress)], { type: "application/json" }));
    const a = document.createElement("a");
    a.href = url;
    a.download = `paperbeaver-progress-${day}.json`;
    a.click();
    URL.revokeObjectURL(url);
    setSaid("Saved to your downloads. Send the file to your other device and open it there on this page.");
  };
  const open = async (file: File | undefined) => {
    if (!file) return;
    const good = load(await file.text().catch(() => ""));
    setSaid(good ? "Added. Your progress from both devices is here now." : "This is not a paperbeaver progress file.");
  };
  return (
    <details>
      <summary>
        <span className="grow">Use your progress on another device</span>
      </summary>
      <p>Save your progress as a file here. Then open this page on the other device and add the file.</p>
      <div className="row">
        <Button onClick={save}>Save my progress as a file</Button>
        <label className="file">
          Add a progress file
          <input
            id="progress-file"
            type="file" // no `accept`: Android greys out a .json file that an app saved with another type
            onChange={(e) => {
              void open(e.target.files?.[0]);
              e.target.value = "";
            }}
          />
        </label>
      </div>
      <output className="small">{said}</output>
    </details>
  );
}

/** The first plan: study for 12 days, and keep the rest of the window for a second and third try. */
const FIRST_TRY = 12;

function PlanForm({
  progress: p,
  day,
  save,
}: {
  progress: Progress;
  day: string;
  save: (start: string, test: string) => void;
}) {
  const [start, setStart] = useState(p.plan?.start ?? day);
  const [test, setTest] = useState(p.plan?.test ?? addDays(day, FIRST_TRY));
  const [open, setOpen] = useState(!p.plan || p.plan.test < day);
  const end = isDay(start) ? lastDay(start) : null;
  const bad =
    !end || !isDay(test)
      ? "Fill in both dates."
      : test < start || test > end
        ? `Pick a test day from ${friendly(start)} to ${friendly(end)}.`
        : "";
  if (!open && p.plan)
    return (
      <div className="plan row">
        <p className="grow">
          First try <b>{friendly(p.plan.test)}</b>. Your window ends <b>{friendly(lastDay(p.plan.start))}</b>. You have{" "}
          {EXAM.tries} tries in it.
        </p>
        <Button onClick={() => setOpen(true)}>Change the dates</Button>
      </div>
    );
  return (
    <form
      className="card"
      onSubmit={(e) => {
        e.preventDefault();
        if (!bad) save(start, test);
      }}
    >
      <h2>Set your dates</h2>
      <p>
        You have {EXAM.windowDays} days and {EXAM.tries} tries, counted from the start date in your invitation. Take the
        first try early. The dates decide how many new questions you get each day. They are never sent anywhere.
      </p>
      <div className="row fields">
        <label>
          Start date in the invitation
          <input id="plan-start" type="date" value={start} onChange={(e) => setStart(e.target.value)} />
        </label>
        <label>
          Day of your first try
          <input id="plan-test" type="date" value={test} onChange={(e) => setTest(e.target.value)} />
        </label>
        <Button type="submit" disabled={bad !== ""}>
          Save the dates
        </Button>
      </div>
      <output className="small">{bad || (end ? `Your last day is ${friendly(end)}.` : "")}</output>
    </form>
  );
}
