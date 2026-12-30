// Loads evals/cases/*.json and checks their shape.
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

export const ROOT = join(import.meta.dirname, "..", "..");

const CASES = join(ROOT, "evals", "cases");
const isCaseFile = (e) => e.isFile() && e.name.endsWith(".json");

export function loadCases(dir = CASES) {
  return readdirSync(dir, { withFileTypes: true })
    .filter(isCaseFile)
    .map((e) => e.name)
    .sort()
    .flatMap((f) => JSON.parse(readFileSync(join(dir, f), "utf8")));
}

export function checkCases(cases, dir = CASES) {
  // macOS makes .DS_Store by itself; any other file here must be a case file.
  const bad = readdirSync(dir, { withFileTypes: true })
    .filter((e) => !isCaseFile(e) && e.name !== ".DS_Store")
    .map((e) => `evals/cases/${e.name}: not read; a case file is a .json file`);
  const ids = new Set();
  for (const c of cases) {
    for (const key of ["id", "skill", "set", "should", "input", "expect", "check"])
      if (!c[key]) bad.push(`${c.id}: needs '${key}'`);
    if (!["tuned", "held-out"].includes(c.set)) bad.push(`${c.id}: set is tuned or held-out`);
    if (!["act", "refrain"].includes(c.should)) bad.push(`${c.id}: should is act or refrain`);
    if (!existsSync(join(ROOT, "skills", c.skill, "SKILL.md"))) bad.push(`${c.id}: no skill '${c.skill}'`);
    if (ids.has(c.id)) bad.push(`${c.id}: id used twice`);
    ids.add(c.id);
  }
  for (const skill of readdirSync(join(ROOT, "skills")))
    if (!cases.some((c) => c.skill === skill)) bad.push(`skill ${skill} has no case`);
  return bad;
}
