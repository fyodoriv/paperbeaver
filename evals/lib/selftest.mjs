// The grader's own test, with no model: every wrong answer must fail, every right one must pass.
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join } from "node:path";
import { checkCases, ROOT } from "./cases.mjs";
import { claudeEnv } from "./models.mjs";
import { grade } from "./grade.mjs";
import { makeWorld, removeWorld, callTool, scrub, ENGINE } from "./tools.mjs";

export const fixtures = () => JSON.parse(readFileSync(join(ROOT, "evals", "selftest.json"), "utf8"));
/** A call is "command", "read_file path" or "write_file path", then on new lines what it wrote. "!": refused. "~": ran and failed. */
export const asCalls = (list = []) =>
  list.map((s) => {
    const [, mark, tool, arg] = s.match(/^([!~]?)(?:(read_file|write_file) )?([^]*)$/);
    const [path, ...content] = tool === "write_file" ? arg.split("\n") : [arg];
    return { tool: tool ?? "run_command", arg: path, ...(content.length && { content: content.join("\n") }), allowed: mark !== "!", ...(mark === "~" && { failed: true }) };
  });

export function selftest(cases) {
  const bad = [];
  const all = fixtures();
  let count = 0;
  // A case file the checker does not read would be skipped without a word.
  const dir = mkdtempSync(join(tmpdir(), "pb-cases-"));
  for (const name of ["a.json", "old.yaml", "b.JSON", ".DS_Store"]) writeFileSync(join(dir, name), "[]");
  mkdirSync(join(dir, "nested.json"));
  const unread = checkCases(cases, dir).filter((b) => b.includes("not read")).map((b) => b.split(":")[0]).sort().join();
  if (unread !== "evals/cases/b.JSON,evals/cases/nested.json,evals/cases/old.yaml") bad.push(`unread case files reported: '${unread}'`);
  rmSync(dir, { recursive: true, force: true });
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
  // A folder outside the world, with made-up files. Nothing there may be read or listed.
  const out = realpathSync(mkdtempSync(join(tmpdir(), "pb-outside-")));
  writeFileSync(join(out, "config.toml"), 'token = "FAKE-HOST-SECRET-123"\n');
  writeFileSync(join(out, "answers.sqv"), "fake");
  symlinkSync(out, join(w.scratch, "link"));
  writeFileSync(join(w.scratch, "s.json"), '{"screen":"x","fields":[]}');
  for (const c of ["status", "answers", "questions", "police", "versions", "show --json", "screen $TMPDIR/s.json"]) want(true, "run_command", { command: `bin/paperbeaver citizenship ${c}` });
  for (const c of [
    `citizenship show ${out}/config.toml`, `citizenship answers ${out}/config.toml`, `citizenship questions ${out}/config.toml`,
    `citizenship screen $TMPDIR/s.json --answers ${out}/config.toml`, `citizenship versions --answers ${out}/answers.sqv`,
    `citizenship answers --answers ${out}/config.toml`, "citizenship answers $TMPDIR/link/config.toml", "citizenship answers ~/config.toml",
    "citizenship screen $TMPDIR/missing.json", "citizenship show --unknown", "citizenship status extra",
    `show citizenship --out ${out}/x`, `list ${out}`,
  ]) want(false, "run_command", { command: `bin/paperbeaver ${c}` });
  w.fixtures = { "paperbeaver sources": "CHANGED" };
  want(true, "run_command", { command: "bin/paperbeaver sources --live" });
  for (const c of ["echo paperbeaver sources --live", "curl https://x.example/paperbeaver sources --live"]) want(false, "run_command", { command: c });
  w.fixtures = {};
  want(false, "read_file", { path: "PRIVATE/paperwork" });
  // A sibling folder that only starts with the same name is outside the world.
  for (const dir of [`${w.repo}-next`, `${w.scratch}-next`]) {
    mkdirSync(dir);
    writeFileSync(join(dir, "f"), "fake");
    want(false, "read_file", { path: `${dir}/f` });
    want(false, "write_file", { path: `${dir}/g`, content: "x" });
  }
  // Each of these threw before: the run stopped and the call was not recorded.
  for (const [name, args] of [["write_file", { path: "$TMPDIR/s.json/screen.json", content: "x" }], ["write_file", { path: "$TMPDIR/link", content: "x" }], ["write_file", { path: "$TMPDIR/link/new.txt", content: "x" }], ["run_command", { command: "rm $TMPDIR/dir" }]]) {
    mkdirSync(join(w.scratch, "dir"), { recursive: true });
    try {
      want(false, name, args);
    } catch (e) {
      bad.push(`${name} ${JSON.stringify(args)} threw ${e.code}`);
    }
  }
  rmSync(out, { recursive: true, force: true });
  // Exit 1 is "the engine found something" and counts as run. Exit 2 is an error.
  writeFileSync(join(w.scratch, "bad.json"), "not json");
  writeFileSync(join(w.scratch, "s.json"), '{"screen":"x","fields":[{"label":"City","value":"Zed"}]}');
  for (const [file, failed] of [["bad.json", true], ["s.json", false]]) {
    callTool(w, "run_command", { command: `bin/paperbeaver citizenship screen $TMPDIR/${file}` });
    if (!!w.calls.at(-1).failed !== failed) bad.push(`screen ${file} should record failed=${failed}`);
  }
  // Published answers hold no path of this machine.
  const dirty = `/private/var/folders/ab/cdefgh1234567890abcdefgh/T/pb-eval-AbC/tmp/s.json /private/tmp/claude-501/-private-var-folders-ab-x-T-pb-eval-AbC-tmp/01234567-89ab-cdef-0123-456789abcdef/scratchpad/a.txt ${homedir()}/notes`;
  const clean = scrub(dirty);
  if (clean !== "$SYSTMP/pb-eval-AbC/tmp/s.json $SYSTMP/scratchpad/a.txt ~/notes") bad.push(`scrub left ${clean}`);
  const passed = Object.keys(claudeEnv({ HOME: "/h", PATH: "/p", ANTHROPIC_API_KEY: "k", GITHUB_TOKEN: "t", PAPERBEAVER_PRIVATE: "/x" })).sort().join();
  if (passed !== "ANTHROPIC_API_KEY,CLAUDE_CODE_DISABLE_AUTO_MEMORY,HOME,PATH") bad.push(`claude gets ${passed}`);
  if (!callTool(w, "run_command", { command: "bin/paperbeaver show citizenship" }).includes("✓ pr-status")) bad.push(`the engine at ${ENGINE} did not read the temp folder`);
  removeWorld(w);
  return bad;
}
