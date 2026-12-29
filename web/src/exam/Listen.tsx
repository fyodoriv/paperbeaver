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
        minutes. A podcast app keeps your place.
      </p>
      <ol>
        <li>
          Copy the address: <Copy text={FEED} label="Copy the podcast address" />
        </li>
        <li>Add the show by its address in your podcast app:</li>
      </ol>
      <dl className="apps">
        <dt>iPhone</dt>
        <dd>In Podcasts: Library, the … button, Follow a Show by URL. Paste, then tap Follow.</dd>
        <dt>Android</dt>
        <dd>
          In <Out href="https://antennapod.org/documentation/getting-started/subscribe">AntennaPod</Out> (free, no
          account): the … button, Add Podcast, the choice for an RSS address. Paste and confirm.
        </dd>
        <dt>Windows</dt>
        <dd>Nothing to add: open a chapter below. It plays in your browser, and you can save the file.</dd>
        <dt>Mac</dt>
        <dd>In Podcasts: File, Follow a Show by URL. Paste, then click Follow.</dd>
      </dl>
      <details>
        <summary>
          <span className="grow">Play one chapter without an app</span>
        </summary>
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
