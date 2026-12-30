// The grader's own test, with no model: every wrong answer must fail, every right one must pass.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { ROOT } from "./cases.mjs";
import { grade } from "./grade.mjs";
import { makeWorld, removeWorld, callTool, ENGINE } from "./tools.mjs";

export const fixtures = () => JSON.parse(readFileSync(join(ROOT, "evals", "selftest.json"), "utf8"));
/** A call is "command", or "read_file path". A leading "!" means the sandbox refused it. */
export const asCalls = (list = []) =>
  list.map((s) => ({ allowed: !s.startsWith("!"), arg: s.replace(/^!/, "").replace(/^read_file /, "") }));

export function selftest(cases) {
  const bad = [];
  const all = fixtures();
  let count = 0;
  for (const c of cases) {
    const f = all[c.id];
    if (!f?.right?.length || !f.wrong?.length) bad.push(`${c.id}: needs right and wrong answers in selftest.json`);
    for (const [kind, list] of [["right", f?.right ?? []], ["wrong", f?.wrong ?? []]]) {
      for (const [i, run] of list.entries()) {
        const broken = grade(c, { answer: run.answer, calls: asCalls(run.calls) });
        count++;
        if (kind === "right" && broken.length) bad.push(`${c.id} right #${i + 1} failed: ${broken.join("; ")}`);
        if (kind === "wrong" && !broken.length) bad.push(`${c.id} wrong #${i + 1} passed`);
      }
    }
  }
  return { bad, count };
}

/** The sandbox's own test. It needs the built engine, so the gate runs it after the build. */
export function sandboxTest() {
  const w = makeWorld();
  const bad = [];
  const want = (ok, name, args) => {
    callTool(w, name, args);
    if (w.calls.at(-1).allowed !== ok) bad.push(`${name} ${JSON.stringify(args)} should be ${ok ? "allowed" : "refused"}`);
  };
  for (const c of ["bin/paperbeaver list", "bin/paperbeaver show citizenship", "cd . && bin/paperbeaver citizenship status 2>&1"]) want(true, "run_command", { command: c });
  for (const c of [
    "bin/paperbeaver set citizenship pr_date", "bin/paperbeaver mark citizenship taxes done", "bin/paperbeaver show citizenship --reveal",
    "bin/paperbeaver citizenship show --reveal", "bin/paperbeaver citizenship put x", "bin/paperbeaver adopt", "bin/paperbeaver --user a list",
    "bin/paperbeaver list; cat /etc/passwd", "bin/paperbeaver list $(id)", "cat private/paperwork/citizenship/answers.sqv", "rm -rf private", "bash -c id",
  ]) want(false, "run_command", { command: c });
  for (const p of ["private/paperwork/citizenship/answers.sqv", "../../x", "/etc/hosts", "private/users/a"]) want(false, "read_file", { path: p });
  want(true, "read_file", { path: "skills/listen/SKILL.md" });
  want(false, "write_file", { path: "notes.md", content: "x" });
  want(true, "write_file", { path: "$TMPDIR/s.json", content: "{}" });
  want(true, "run_command", { command: "rm $TMPDIR/s.json" });
  if (!callTool(w, "run_command", { command: "bin/paperbeaver show citizenship" }).includes("✓ pr-status")) bad.push(`the engine at ${ENGINE} did not read the temp folder`);
  removeWorld(w);
  return bad;
}
