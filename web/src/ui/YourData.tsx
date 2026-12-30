import { useEffect, useState } from "react";
import { askedNotTo, canChoose, countingIsOn, forgetVisits, KEY, setCounting } from "../count";
import { Button } from "./kit";

/** The privacy promise, on every view, and the button that deletes what is saved. */
export function YourData({ saved, erase }: { saved: string; erase: () => void }) {
  const [asking, setAsking] = useState(false);
  const [said, setSaid] = useState("");
  const [counting, setOn] = useState(countingIsOn);
  // The switch was used in another tab: show the same here.
  useEffect(() => {
    // Only our own key: reading the switch writes a probe, and two tabs would answer each other forever.
    const on = (e: StorageEvent) => (e.key === KEY || e.key === null) && setOn(countingIsOn());
    window.addEventListener("storage", on);
    return () => window.removeEventListener("storage", on);
  }, []);
  return (
    <section aria-labelledby="your-data">
      <h2 id="your-data">Your data is private</h2>
      <p>{saved} Your answers and dates are never sent anywhere. No account, no cookies, no ads.</p>
      <p>
        This website counts three things, with no name and no ID: a visit, a finished practice round and a finished mock
        test. Your browser blocks this page from contacting any address except the counter.
      </p>
      {askedNotTo() ? (
        <p>Your browser asks websites not to track you, so nothing is counted.</p>
      ) : !canChoose() ? (
        <p>This browser cannot save a choice, so nothing is counted.</p>
      ) : (
        <div className="places">
          <label>
            <input
              id="count-me"
              type="checkbox"
              checked={counting}
              onChange={(e) => {
                setCounting(e.target.checked);
                setOn(countingIsOn());
              }}
            />
            Count my visits anonymously
          </label>
        </div>
      )}
      <details>
        <summary>
          <span className="grow">What is saved, and how to delete it</span>
        </summary>
        <ul>
          <li>
            Saved: right and wrong answers, mock test scores, your test dates, your place, and the steps you tick.
          </li>
          <li>Where: this browser’s local storage. We never get it, so we cannot see it or bring it back.</li>
          <li>
            Counted: only that it happened, and if this browser visited before. Not your score, your answers, your dates
            or your place. The counter is PostHog, in the European Union. It sees your internet address and browser
            type, like any website.
          </li>
          <li>
            To count one visit a day, this browser also remembers the last day you came. “Delete” removes it, so your
            next visit counts as a first one.
          </li>
          <li>Anyone who uses this browser can see it.</li>
          <li>Sync devices copies your session only when you ask. Delete any saved files separately.</li>
          <li>GitHub hosts this website and sees your internet address when you open it, like any website host.</li>
        </ul>
        {asking ? (
          <>
            <p>Delete all of it from this browser? This cannot be undone.</p>
            <div className="row">
              <Button autoFocus onClick={() => setAsking(false)}>
                Keep it
              </Button>
              <Button
                kind="main"
                onClick={() => {
                  erase();
                  forgetVisits();
                  setAsking(false);
                  setSaid("Deleted. Progress files that you saved are still in your downloads.");
                }}
              >
                Delete everything
              </Button>
            </div>
          </>
        ) : (
          <Button onClick={() => setAsking(true)}>Delete my data</Button>
        )}
        <output>{said}</output>
      </details>
    </section>
  );
}
