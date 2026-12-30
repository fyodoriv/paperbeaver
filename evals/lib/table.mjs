// Writes the results table into evals/README.md from evals/results/*.json.
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { ROOT } from "./cases.mjs";

const START = "<!-- results:start -->";
const END = "<!-- results:end -->";

export function table(cases) {
  const dir = join(ROOT, "evals", "results");
  const results = readdirSync(dir).filter((f) => f.endsWith(".json")).map((f) => JSON.parse(readFileSync(join(dir, f), "utf8")));
  const name = (r) => `${r.model}${r.label ? ` (${r.label})` : ""}`;
  results.sort((a, b) => name(a).localeCompare(name(b))); // each "after" run follows its "before"
  const score = (r, set) => {
    const rows = Object.values(r.cases).filter((c) => !set || c.set === set);
    const sum = (k) => rows.reduce((n, c) => n + c[k], 0);
    const runs = sum("runs");
    return runs ? `${sum("passes")}/${runs} (${Math.round((100 * sum("passes")) / runs)} %)` : "–";
  };
  const every = (r) => `${Object.values(r.cases).filter((c) => c.passes === c.runs).length}/${Object.keys(r.cases).length}`;
  const lines = [
    "| Model | Date | Commit | Tuned runs | Held-out runs | All runs | Cases that pass every run |",
    "|---|---|---|---|---|---|---|",
    ...results.map((r) => `| ${name(r)} | ${r.date} | \`${r.commit}\` | ${score(r, "tuned")} | ${score(r, "held-out")} | ${score(r)} | ${every(r)} |`),
    "",
    "Passes per case:",
    "",
    `| Case | Set | ${results.map(name).join(" | ")} |`,
    `|---|---|${results.map(() => "---").join("|")}|`,
    ...cases.map((c) => `| ${c.id} | ${c.set} | ${results.map((r) => (r.cases[c.id] ? `${r.cases[c.id].passes}/${r.cases[c.id].runs}` : "–")).join(" | ")} |`),
  ];
  const readme = join(ROOT, "evals", "README.md");
  const text = readFileSync(readme, "utf8");
  const [head, tail] = [text.split(START)[0], text.split(END)[1]];
  writeFileSync(readme, `${head}${START}\n${lines.join("\n")}\n${END}${tail}`);
  console.log(lines.join("\n"));
  return 0;
}
