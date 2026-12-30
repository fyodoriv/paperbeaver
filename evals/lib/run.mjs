// evals/run.sh: with no --model, checks the cases and the grader. With --model, runs them.
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { parseArgs } from "node:util";
import { checkCases, loadCases, ROOT } from "./cases.mjs";
import { grade } from "./grade.mjs";
import { judge } from "./judge.mjs";
import { runModel, systemText } from "./models.mjs";
import { asCalls, fixtures, sandboxTest, selftest } from "./selftest.mjs";
import { ENGINE, makeWorld, removeWorld, scrub } from "./tools.mjs";
import { table } from "./table.mjs";

const { values: opt } = parseArgs({
  options: {
    model: { type: "string" },
    runs: { type: "string", default: "5" },
    case: { type: "string", multiple: true },
    judge: { type: "string", default: "none" },
    label: { type: "string", default: "" },
    "judge-selftest": { type: "boolean" },
    sandbox: { type: "boolean" },
    regrade: { type: "string" },
    resume: { type: "string" },
    table: { type: "boolean" },
  },
});

const cases = loadCases();
const git = (...a) => execFileSync("git", a, { cwd: ROOT, encoding: "utf8" }).trim();
const picked = opt.case ? cases.filter((c) => opt.case.includes(c.id)) : cases;

function gate() {
  const bad = checkCases(cases);
  const test = selftest(cases);
  bad.push(...test.bad);
  for (const b of bad) console.log(`FAIL ${b}`);
  if (!bad.length) console.log(`evals: ${cases.length} cases ok; the grader judged ${test.count} fixed answers right. No model was called.`);
  return bad.length ? 1 : 0;
}

/** How often the judge disagrees with the labels of the fixed answers. */
async function judgeSelftest() {
  if (opt.judge === "none") throw new Error("name the judge: --judge qwen3:14b");
  const all = fixtures();
  let total = 0, wrong = 0;
  for (const c of picked.filter((c) => c.check.judge)) {
    for (const [want, list] of [[true, all[c.id].right], [false, all[c.id].judged_wrong ?? []]]) {
      for (const run of list) {
        const got = await judge(opt.judge, c, { answer: run.answer, calls: asCalls(run.calls) });
        total++;
        if (got.pass !== want) {
          wrong++;
          console.log(`disagree ${c.id} (label ${want ? "PASS" : "FAIL"}): ${got.evidence}`);
        }
      }
    }
  }
  console.log(`judge ${opt.judge}: disagrees with the labels on ${wrong} of ${total}`);
  return 0;
}

async function gradeRun(c, run) {
  const broken = grade(c, run);
  let judged;
  if (!broken.length && c.check.judge && opt.judge !== "none") {
    judged = await judge(opt.judge, c, run);
    if (!judged.pass) broken.push("judge");
  }
  return { ...run, broken, judged: judged?.evidence };
}

function save(result, runs) {
  for (const c of cases) {
    const mine = runs.filter((r) => r.id === c.id);
    if (mine.length) result.cases[c.id] = { set: c.set, passes: mine.filter((r) => !r.broken.length).length, runs: mine.length, broken: tally(mine.flatMap((r) => r.broken)) };
  }
  const dir = join(ROOT, "evals", "results");
  const logs = join(ROOT, ".metrics", "evals");
  mkdirSync(dir, { recursive: true });
  mkdirSync(logs, { recursive: true });
  const name = `${result.date}-${result.model.replace(/[^a-z0-9.]+/gi, "-")}${result.label && `-${result.label}`}`;
  writeFileSync(join(dir, `${name}.json`), `${JSON.stringify(result, null, 1)}\n`);
  writeFileSync(join(logs, `${name}.json`), JSON.stringify({ result, runs }, null, 1));
  // The answers are made-up data; they are published so anyone can grade them again.
  mkdirSync(join(dir, "answers"), { recursive: true });
  writeFileSync(join(dir, "answers", `${name}.json`), `${scrub(JSON.stringify({ result, runs }, null, 1))}\n`);
  console.log(`results: evals/results/${name}.json (answers: evals/results/answers/${name}.json)`);
}

const tally = (list) => list.reduce((t, x) => ({ ...t, [x]: (t[x] ?? 0) + 1 }), {});

function report(result) {
  for (const [id, r] of Object.entries(result.cases)) console.log(`${r.passes}/${r.runs}  ${r.set.padEnd(8)}  ${id}`);
  for (const set of ["tuned", "held-out", undefined]) {
    const rows = Object.values(result.cases).filter((r) => !set || r.set === set);
    const sum = (k) => rows.reduce((n, r) => n + r[k], 0);
    console.log(`${set ?? "total"}: ${sum("passes")} of ${sum("runs")} runs pass; ${rows.filter((r) => r.passes === r.runs).length} of ${rows.length} cases pass every run`);
  }
}

async function evaluate() {
  if (!existsSync(ENGINE)) throw new Error("build first: bin/paperbeaver build");
  const n = Number(opt.runs);
  const old = opt.resume ? JSON.parse(readFileSync(opt.resume, "utf8")) : undefined;
  const runs = old?.runs ?? [];
  const result = old?.result ?? {
    date: new Date().toISOString().slice(0, 10),
    commit: git("rev-parse", "--short", "HEAD") + (git("status", "--porcelain", "--", "skills", "prompts", "AGENTS.md", "evals/cases", "evals/lib") ? "-dirty" : ""),
    model: opt.model,
    judge: opt.judge,
    label: opt.label,
    cases: {},
  };
  if (result.model !== opt.model) throw new Error(`--resume holds ${result.model}, not ${opt.model}`);
  for (const c of picked) {
    const system = systemText(c.skill);
    for (let i = 1; i <= n; i++) {
      if (runs.some((r) => r.id === c.id && r.run === i)) continue;
      const world = makeWorld(c);
      const started = Date.now();
      try {
        const answer = await runModel(opt.model, system, c.input, world);
        const run = await gradeRun(c, { id: c.id, run: i, answer, calls: world.calls });
        runs.push(run);
        console.log(`${c.id} ${i}/${n} ${run.broken.length ? `FAIL: ${run.broken.join("; ")}` : "pass"} (${Math.round((Date.now() - started) / 1000)} s)`);
      } finally {
        removeWorld(world);
      }
    }
    save(result, runs); // after each case, so a stop keeps what ran
  }
  report(result);
  return 0;
}

/** Grades saved answers again, after a fix of the grader. The models do not run. */
async function regrade() {
  const { result, runs } = JSON.parse(readFileSync(opt.regrade, "utf8"));
  const again = [];
  for (const r of runs) again.push(await gradeRun(cases.find((c) => c.id === r.id), { id: r.id, run: r.run, answer: r.answer, calls: r.calls }));
  opt.judge = result.judge;
  result.cases = {};
  save(result, again);
  report(result);
  return 0;
}

let code;
if (opt.sandbox) {
  const bad = sandboxTest();
  console.log(bad.length ? bad.map((b) => `FAIL ${b}`).join("\n") : "evals: the sandbox runs read commands and refuses the rest");
  code = bad.length ? 1 : 0;
} else if (opt.table) code = table(cases);
else if (opt["judge-selftest"]) code = await judgeSelftest();
else if (opt.regrade) code = await regrade();
else if (opt.model) code = await evaluate();
else code = gate();
process.exitCode = code;
