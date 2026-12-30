import { Out } from "../ui/kit";
import { NO_PARTIES, PLACES, type Place, gaps } from "./core";

/** What the questions for a place do not cover, and where to look it up. */
export function OfficeGaps({ id }: { id: Place }) {
  return (
    <>
      {NO_PARTIES.includes(id) && <p className="small">{PLACES[id]} has no parties, so it has no opposition leader.</p>}
      {gaps(id).map((g) => (
        <p className="small" key={g.office} data-gap={g.office}>
          Not in these questions: the {g.name}. {g.why} Look it up: <Out href={g.href}>{g.label}</Out>.
        </p>
      ))}
    </>
  );
}
