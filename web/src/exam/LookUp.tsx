import { Out } from "../ui/kit";
import { LOOK_UP, PLACES, type Place } from "./core";

/** For a place with no checked question: where to read its office holders. */
export function LookUp({ id }: { id: Place }) {
  return (
    <p className="small">
      This app has no office questions for {PLACES[id]}. Look up its premier, its Lieutenant Governor or Commissioner
      and its opposition leader:{" "}
      {LOOK_UP[id]?.map(([label, href], i) => (
        <span key={href}>
          {i > 0 && ", "}
          <Out href={href}>{label}</Out>
        </span>
      ))}
      .
    </p>
  );
}
