import { Out } from "../ui/kit";
import { OfficeGaps } from "./OfficeGaps";
import { EXAM, GUIDE, type Progress } from "./core";

const IRCC = "https://www.canada.ca/en/immigration-refugees-citizenship/services/canadian-citizenship/test";
export const PAGES = {
  online: `${IRCC}/online.html`,
  results: `${IRCC}/results.html`,
  study: `${IRCC}/study.html`,
};
/** Official facts, read on canada.ca on 2026-12-29. The id keeps a tick when the words change. */
const LISTS: { title: string; items: [string, string][] }[] = [
  {
    title: "This week",
    items: [
      ["invite", "Read the start date in your invitation. Your 30 days count from it."],
      [
        "computer",
        "Get a computer, laptop or tablet with a webcam. A phone, Chrome on an iPad and a Surface Pro do not work.",
      ],
      ["browser", "Use Chrome or Safari, with a stable internet connection."],
      ["id", "Find your PR card (an expired one is fine) or another valid photo ID with your signature."],
      [
        "numbers",
        "Have your application number and your UCI (the client number on your invitation) on paper. Never type them into this app.",
      ],
      ["names", "Learn who represents you: your Member of Parliament and your member of the provincial legislature."],
      ["office", "Practice “Who holds office now” again. Those answers can change."],
    ],
  },
  {
    title: "Just before you start",
    items: [
      ["vpn", "Turn off your VPN."],
      ["tabs", "Close every other tab and program. Put away notes, books and other devices."],
      ["room", "Sit alone in a quiet, bright room. Keep papers with personal details out of the picture."],
      ["link", "Sign in to get the test link by email. The link works for 15 minutes."],
      ["photo", "Take the photo of your ID, not of your face, when the site asks for the ID."],
    ],
  },
  {
    title: "During the test",
    items: [
      ["back", "Never press the browser’s back button."],
      [
        "timer",
        "The timer never stops, even if you lose the connection. Sign in again at once: your answers are kept.",
      ],
      ["blank", "Answer every question. A guess can be right; a blank cannot."],
    ],
  },
  {
    title: "Right after",
    items: [
      ["print", "Print or email yourself the result page before you close it. You cannot open it again."],
      ["official", "Wait for an officer to make the result official. That takes a few days or a few weeks."],
      ["tracker", "Look at the online application status tracker for the next step."],
    ],
  },
];

export function TestDay({ progress: p, tick }: { progress: Progress; tick: (id: string, on: boolean) => void }) {
  return (
    <section>
      <h1>Test day, step by step</h1>
      <p>
        The rules come from <Out href={PAGES.online}>the official test page</Out>. Read your invitation too: when it
        says something else, it is right.
      </p>
      {LISTS.map((l) => (
        <div key={l.title}>
          <h2>{l.title}</h2>
          <ul className="ticks">
            {l.items.map(([id, text]) => (
              <li key={id}>
                <label>
                  <input
                    id={`tick-${id}`}
                    type="checkbox"
                    checked={p.ticks[id]?.on ?? false}
                    onChange={(e) => tick(id, e.target.checked)}
                  />
                  <span>{text}</span>
                </label>
              </li>
            ))}
          </ul>
        </div>
      ))}
      <h2>Find your representatives</h2>
      <p>
        <Out href="https://www.ourcommons.ca/members/en/search">Your Member of Parliament</Out>, by postal code.{" "}
        {!p.place ? (
          <>
            For your province or territory, look up four names on its official site: the Lieutenant Governor or
            Commissioner, the Premier, the party in opposition, and your own representative. Choose where you live on
            Today to practise them.
          </>
        ) : p.place.id === "toronto" || p.place.id === "ontario" ? (
          <>
            In Ontario:{" "}
            <Out href="https://www.ola.org/en/members/current">your Member of Provincial Parliament (MPP)</Out>.
          </>
        ) : (
          <>Your provincial or territorial legislature lists your own representative on its site.</>
        )}
      </p>
      {p.place && <OfficeGaps id={p.place.id} />}
      <h2>If it does not go well</h2>
      <p>
        You have {EXAM.tries} tries in your {EXAM.windowDays} days. After three failed tries, the immigration department
        (IRCC) invites you to a hearing with an officer. If the site breaks and you cannot return within {EXAM.minutes}{" "}
        minutes, write to the address in your invitation. <Out href={PAGES.results}>Results and next steps</Out>
      </p>
      <h2>What is official</h2>
      <p>
        Every real question comes from <Out href={`${GUIDE}.html`}>Discover Canada</Out>. The questions here are
        practice questions written from it, not the real ones. IRCC also has{" "}
        <Out href={PAGES.study}>its own study page</Out>. The official pages do not say if you can go back to an earlier
        question, so do not count on it.
      </p>
    </section>
  );
}
