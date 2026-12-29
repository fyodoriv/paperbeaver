import { useState } from "react";
import { Button } from "./kit";

/** The privacy promise, on every view, and the button that deletes what is saved. */
export function YourData({ saved, erase }: { saved: string; erase: () => void }) {
  const [asking, setAsking] = useState(false);
  const [said, setSaid] = useState("");
  return (
    <section aria-labelledby="your-data">
      <h2 id="your-data">Your data is private</h2>
      <p>
        {saved} Nothing you do here is sent anywhere: no account, no cookies, no tracking. Your browser also blocks this
        page from contacting other sites by itself.
      </p>
      <details>
        <summary>
          <span className="grow">What is saved, and how to delete it</span>
        </summary>
        <ul>
          <li>
            Saved: right and wrong answers, mock test scores, your test dates, your place, and the steps you tick.
          </li>
          <li>Where: this browser’s local storage. We never get it, so we cannot see it or bring it back.</li>
          <li>Anyone who uses this browser can see it.</li>
          <li>A progress file goes only where you send it.</li>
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
