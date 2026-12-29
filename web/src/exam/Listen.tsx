import { Copy, Out } from "../ui/kit";
import audio from "./audio.json";

const FEED = `${audio.site}listen.xml`;
const time = (s: number) => (s < 60 ? "1 min" : `${Math.round(s / 60)} min`);
const total = Math.round(audio.chapters.reduce((n, c) => n + c.seconds, 0) / 60);

/** The official guide as audio. The page itself loads nothing: each link opens another app or site. */
export function Listen() {
  return (
    <div className="card" id="listen">
      <h2>Listen to the book</h2>
      <p>
        The official guide, read aloud: {audio.chapters.length} chapters, {Math.floor(total / 60)} hours {total % 60}{" "}
        minutes. Podcasts keeps your place. Download the chapters there to play them offline.
      </p>
      <div className="row">
        <a className="btn main" href={FEED.replace("https:", "podcast:")}>
          Open in Podcasts
        </a>
        <span className="small">iPhone, iPad or Mac. Then tap Follow.</span>
      </div>
      <details>
        <summary>
          <span className="grow">Android, or one chapter without an app</span>
        </summary>
        <p>In any podcast app, add a show by its address:</p>
        <Copy text={FEED} label="Copy the podcast address" />
        <ul className="chapters">
          {audio.chapters.map((c) => (
            <li key={c.file}>
              <Out href={audio.files + c.file}>{c.title}</Out> <span className="small">{time(c.seconds)}</span>
            </li>
          ))}
        </ul>
      </details>
      <p className="small">
        The recording is from 2017 or earlier. For who holds office now, trust the questions here, not the audio. The
        audio comes from <Out href={audio.page}>canada.ca</Out>, which sees your internet address when you play it.
      </p>
    </div>
  );
}
