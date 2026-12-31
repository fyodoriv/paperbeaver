#!/usr/bin/env node
// Proof of record.mjs: one failure of each kind on a made-up page, then the record is read back.
//   node e2e/record.proof.mjs
import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { browser } from "./browser.mjs";
import { cleanPrints, noPaths, recorder } from "./record.mjs";

cleanPrints();

// It starts browsers and stops one: it ends itself rather than hang a run.
let comfort; // the comfort run below, stopped with the proof
const LIMIT_MS = Number(process.env.PROOF_LIMIT_MS) || 180_000;
setTimeout(() => {
  console.error(`record proof: not done after ${LIMIT_MS / 1000} s, giving up`);
  comfort?.kill();
  process.exit(1); // Playwright kills its browsers on the way out
}, LIMIT_MS).unref();

// No printed line shows a folder or a user name. All these names are made up.
for (const [line, clean] of [
  ["at file:///Users/O'Brien/apps/pb/web/dist/index.html", "at index.html"],
  [
    'navigating to "file:///Users/Mary%20Jane/O%27Brien/index.html", waiting until "load"',
    'navigating to "index.html", waiting until "load"',
  ],
  [
    `EEXIST: file already exists, mkdir '/Users/Mary "MJ" Jane/my dir/dist/record'`,
    "EEXIST: file already exists, mkdir 'record'",
  ],
  ["rename '/home/o'brien/a b/x.tmp' -> '/home/o'brien/x.json'", "rename 'x.tmp' -> 'x.json'"],
  ["Cannot find C:\\Users\\Mary Jane\\pb\\page.html: gone", "Cannot find page.html: gone"],
  ["at file:///C:/Users/Mary%20Jane/pb/index.html", "at index.html"],
  ["at \\\\server\\share\\mary\\x.txt", "at x.txt"],
  ["    at run (/Users/o'brien/pb/web/e2e/comfort.mjs:12:3)", "    at run (comfort.mjs:12:3)"],
  ["EACCES: permission denied, scandir '/Users/Mary Jane'", "EACCES: permission denied, scandir '~'"],
  ["record: ../../Users/mary/x/proof-1.json", "record: proof-1.json"],
  ["see ~/apps/pb/x.md", "see x.md"],
  // Useful text stays as it is.
  ["waiting for getByRole('link', { name: /passport/i })", null],
  ['navigating to "https://proof.test/never", waiting until "load"', null],
  ["record: page answered (3 ms), blank tab no answer (5001 ms)", null],
  ["1 / 2 done and/or dist/record/x.json", null],
])
  assert.equal(noPaths(line), clean ?? line, `a printed line is not clean: ${line}`);

const e2e = path.dirname(fileURLToPath(import.meta.url));
// Every script that prints sends its lines through cleanPrints.
for (const name of fs.readdirSync(e2e).filter((f) => f.endsWith(".mjs") && f !== "record.mjs")) {
  const code = fs.readFileSync(path.join(e2e, name), "utf8");
  if (name !== "navigation-steps.mjs" && code.includes("console."))
    assert.match(code, /^cleanPrints\(\);$/m, `${name} prints without cleanPrints`);
}

const dir = fs.mkdtempSync(path.join(os.tmpdir(), "record-proof-"));
const PAGE = `<style>button{width:120px;height:48px}
  #cover{position:fixed;inset:0;background:#fff8}
  @keyframes go{to{transform:translateX(200px)}} #moving{animation:go .4s linear infinite alternate}</style>
<button id="hidden" style="display:none">h</button><button id="off" disabled>d</button>
<button id="moving">m</button><br><button id="under">u</button><div id="cover">a cover</div>`;

const b = await browser();
const ctx = await b.newContext();
await ctx.route("https://proof.test/**", (r) => r.fulfill({ contentType: "text/html", body: PAGE }));
const rec = recorder(ctx, { label: "proof", dir });
await rec.ready();
const p = await ctx.newPage();
await p.goto("https://proof.test/");

let n = 0;
const read = () => JSON.parse(fs.readFileSync(path.join(dir, `proof-${n}.json`), "utf8"));
async function failedClick(id) {
  // The steps click locators: those carry the target.
  const e = await p
    .locator(`#${id}`)
    .click({ timeout: 500 })
    .catch((x) => x);
  assert.match(e.message, /Timeout/, `#${id} did not time out`);
  await rec.save(p, { step: id, problem: "stopped", error: e });
  n++;
  const r = read();
  assert.equal(r.answers.page.answered, true);
  assert.equal(r.answers.blankTab.answered, true);
  assert.ok(fs.statSync(path.join(dir, r.picture)).size > 500, "no picture");
  assert.equal(r.address, "https://proof.test/");
  assert.match(r.error, /Timeout/);
  return r.target;
}
assert.equal((await failedClick("hidden")).visible, false);
assert.equal((await failedClick("off")).enabled, false);
await p.evaluate(() => document.querySelector("#cover").remove());
assert.equal((await failedClick("moving")).moving, true);
await p.evaluate(() => document.body.insertAdjacentHTML("beforeend", '<div id="cover">a cover</div>'));
assert.match((await failedClick("under")).coveredBy, /a cover/);
console.log("click that times out: hidden, disabled, moving and covered each show");

// Back: a lost press, then a slow page. The record must tell them apart.
await p.evaluate(() => history.pushState(null, "", "#two"));
async function failedBack(press) {
  rec.step();
  rec.press("Back", "#two");
  await press();
  await rec.save(p, { step: "back", problem: "Back: the address stayed #two" });
  n++;
  return read();
}
await p.evaluate(() => {
  console.debug("the first of two");
  console.debug("the second of two");
});
const lost = await failedBack(async () => {});
assert.deepEqual(
  lost.messages.map((m) => m.text).filter((t) => t.endsWith("of two")),
  ["the first of two", "the second of two"],
  "not all messages are kept",
);
assert.equal(lost.answers, undefined, "a failure that is no timeout opened a tab");
assert.equal(lost.later.movedLate, false);
assert.ok(!lost.later.messages.some((m) => m.text.startsWith("e2e-saw popstate")));
// The page moves 1.5 s after the record first reads the address: a slow or paused machine cannot
// make it move before that read.
const realUrl = p.url.bind(p);
const slow = await failedBack(async () => {
  p.url = () => {
    p.url = realUrl;
    p.evaluate(() => setTimeout(() => history.back(), 1500));
    return realUrl();
  };
});
assert.equal(slow.later.movedLate, true);
const saw = slow.later.messages.find((m) => m.text.startsWith("e2e-saw popstate"));
const pageTime = Number(saw.text.split(" ")[2]);
assert.ok(pageTime - slow.presses[0].sentAt >= 1000, "the page time of the press is not late");
console.log("Back: a lost press and a slow page look different, with both times");

// A stuck page and a stuck browser look different: a blank tab is asked too (issue #45).
async function stuck(context, page, label, freeze) {
  const r = recorder(context, { label, dir });
  const tabs = context.pages().length;
  await freeze();
  const e = await page
    .locator("#under")
    .click({ timeout: 500 })
    .catch((x) => x);
  assert.match(e.message, /Timeout/, `${label}: the click did not time out`);
  await r.save(page, { step: label, problem: "stopped", error: e });
  const record = JSON.parse(fs.readFileSync(path.join(dir, `${label}-1.json`), "utf8"));
  assert.equal(record.error, e.message, "the first error is not kept");
  return { ...record, tabsLeft: context.pages().length - tabs };
}

const frozen = await ctx.newPage();
await frozen.goto("https://proof.test/");
const one = await stuck(ctx, frozen, "frozen-page", () =>
  frozen.evaluate(() => {
    setTimeout(() => {
      const end = Date.now() + 60_000;
      while (Date.now() < end);
    }, 0);
  }),
);
assert.equal(one.answers?.page.answered, false, "a frozen page answered");
assert.ok(one.answers.page.ms >= 4900, `the page was given ${one.answers.page.ms} ms`);
assert.equal(one.answers.blankTab.answered, true, `no answer from a blank tab: ${one.answers.blankTab.why}`);
assert.ok(one.answers.blankTab.ms < 5000);
assert.equal(one.tabsLeft, 0, "the blank tab stays open");
assert.ok(!one.messages.some((m) => m.text === "about:blank"), "the blank tab is in the messages");
console.log("a frozen page: the page is silent, a blank tab answers");

// The whole browser stops (a signal Windows does not have: this proof runs on Linux and macOS).
const launch = (o) => chromium.launchServer({ ...o, args: ["--use-mock-keychain", "--password-store=basic"] });
const server = await launch().catch(() => launch({ channel: "chrome" }));
const other = await chromium.connect(server.wsEndpoint());
const otherCtx = await other.newContext();
const silent = await otherCtx.newPage();
await silent.setContent(PAGE);
// Not server.process().kill: after it Node says "killed", and server.kill() then waits for ever.
const { pid } = server.process();
try {
  const two = await stuck(otherCtx, silent, "frozen-browser", async () => process.kill(pid, "SIGSTOP"));
  assert.equal(two.answers.page.answered, false, "a stopped browser answered for the page");
  assert.equal(two.answers.blankTab.answered, false, "a stopped browser opened a blank tab");
  assert.ok(two.answers.blankTab.ms >= 4900);
} finally {
  // Killed, not closed: a browser that was stopped may never finish a polite close.
  await server.kill();
}
console.log("a stopped browser: neither the page nor a blank tab answers");

// What is asked, and in which order. Each step waits for the one before it, so no timing is guessed.
const q = await ctx.newPage();
await q.goto("https://proof.test/");
const order = recorder(ctx, { label: "order", dir });
const saved = (label, i) => JSON.parse(fs.readFileSync(path.join(dir, `${label}-${i}.json`), "utf8"));
const realNewPage = ctx.newPage.bind(ctx);
const realEvaluate = q.evaluate.bind(q);
const realFront = q.bringToFront.bind(q);
const fronts = []; // for each return of the page to the front: was the blank tab closed by then?
const gate = () => {
  let open;
  const opened = new Promise((r) => {
    open = r;
  });
  return { open, opened };
};
/** A blank tab that writes to the console, so a watched tab would show. */
async function talkingTab(words) {
  const tab = await realNewPage();
  await tab.evaluate((w) => console.debug(w), words);
  return tab;
}

const pageAsked = gate();
const tabAsked = gate();
let blank;
ctx.newPage = async () => {
  // The cover goes away before the tab opens: a button looked at after the tab shows no cover.
  await realEvaluate(() => document.querySelector("#cover").remove());
  blank = await talkingTab("from the blank tab");
  const evaluate = blank.evaluate.bind(blank);
  blank.evaluate = (...a) => {
    tabAsked.open();
    return pageAsked.opened.then(() => evaluate(...a));
  };
  return blank;
};
let asked = false;
q.evaluate = (...a) => {
  if (asked) return realEvaluate(...a);
  asked = true;
  pageAsked.open();
  return tabAsked.opened.then(() => realEvaluate(...a));
};
q.bringToFront = () => {
  fronts.push(blank?.isClosed() ?? false);
  return realFront();
};
const covered = await q
  .locator("#under")
  .click({ timeout: 500 })
  .catch((x) => x);
assert.match(covered.message, /Timeout/);
await order.save(q, { step: "order", problem: "stopped", error: covered });
ctx.newPage = realNewPage;
const first = saved("order", 1);
assert.match(String(first.target.coveredBy), /a cover/, "the button was looked at after the blank tab");
assert.equal(first.answers.page.answered, true, "the page and the tab were not asked at the same time");
assert.equal(first.answers.blankTab.answered, true, "the page and the tab were not asked at the same time");
assert.deepEqual(fronts, [true], "the page did not come back to the front after the blank tab closed");
assert.deepEqual(first.messages, [], "the blank tab is watched");
console.log("the button first, then both asked at once; the blank tab is not watched, the page comes back");

const next = await ctx.newPage();
await next.evaluate(() => console.debug("after the question"));
await order.save(q, { step: "next", problem: "stopped" });
await next.close();
assert.ok(
  saved("order", 2).messages.some((m) => m.text === "after the question"),
  "a page opened after the question is not watched",
);
console.log("a page opened after the question is watched");

// A tab that opens after its time limit is still closed, and the page comes back to the front.
const late = gate();
let lateTab;
ctx.newPage = () => (lateTab = late.opened.then(() => talkingTab("from the late tab")));
fronts.length = 0;
blank = undefined;
await order.save(q, { step: "late", problem: "stopped", error: new Error("locator.click: Timeout 500ms exceeded.") });
ctx.newPage = realNewPage;
assert.equal(saved("order", 3).answers?.blankTab.answered, false, "the late tab was in time");
late.open();
blank = await lateTab;
for (let i = 0; i < 50 && !(blank.isClosed() && fronts.length); i++) await new Promise((r) => setTimeout(r, 100));
assert.equal(blank.isClosed(), true, "a tab that opens late stays open");
assert.deepEqual(fronts, [true], "after a late tab the page does not come back to the front");
await order.save(q, { step: "after-late", problem: "stopped" });
assert.ok(!saved("order", 4).messages.some((m) => m.text === "from the late tab"), "a late blank tab is watched");
console.log("a tab that opens late is closed, not watched, and the page comes back");

// A page load that times out asks too, not only a click.
let held;
await ctx.route("https://proof.test/never", (route) => {
  held = route;
});
const load = await q.goto("https://proof.test/never", { timeout: 500 }).catch((x) => x);
assert.match(load.message, /page\.goto: Timeout/);
await held.abort(); // the error is made: a load left open would hold up the end of the proof
await order.save(q, { step: "load", problem: "stopped", error: load });
assert.equal(saved("order", 5).answers?.blankTab.answered, true, "a page load time limit asks nothing");
console.log("a page load that times out asks the page and a blank tab");
await q.close();

// The comfort check. A made-up folder name shows whether a printed line leaks folders.
const odd = path.join(dir, `Mary O'Brien "MJ" %41`);
const proofDir = path.join(odd, "comfort");
fs.mkdirSync(proofDir, { recursive: true });
fs.writeFileSync(
  path.join(proofDir, "ok.html"), // the one view that passes
  '<!doctype html><html lang="en"><head><meta charset="utf-8"><title>ok</title></head><body><main><h1>ok</h1></main></body></html>',
);
const run = await new Promise((resolve) => {
  const env = { ...process.env, COMFORT_PROOF: proofDir };
  comfort = execFile(
    process.execPath,
    [path.join(e2e, "comfort.mjs")],
    { env, timeout: 90_000 },
    (error, stdout, stderr) => resolve({ code: error?.code, out: stdout + stderr }),
  );
});
assert.equal(run.code, 1, `comfort did not fail as expected:\n${run.out}`);
assert.ok(!/Mary|Brien|file:/.test(run.out), `a folder name is printed:\n${run.out}`);
for (const view of ["today with progress", "move progress", "listen"])
  for (const screen of ["phone, light", "phone, dark", "desktop, light", "desktop, dark"])
    assert.ok(
      run.out.includes(`✗ ${view}, ${screen}: did not open: page.goto: net::ERR_FILE_NOT_FOUND at missing.html`),
      `a view that did not open is not a problem: ${view}, ${screen}\n${run.out}`,
    );
assert.match(run.out, /✗ taps and buttons: not checked: page\.goto: /, "a crash in taps and buttons is not a problem");
assert.match(run.out, /16 screens checked, 13 problem\(s\)/, run.out);
const records = fs.readdirSync(proofDir).filter((f) => f.endsWith(".json"));
assert.ok(!records.some((f) => /^comfort-today-(phone|desktop)/.test(f)), "a view that passed is saved as a failure");
assert.equal(records.length, 8, `comfort saved ${records.length} records, not 8`);
console.log("comfort: a broken view fails it, 8 records for all screens, and file names only");

// A recorder error and a crash print file names only.
fs.writeFileSync(path.join(odd, "blocker"), "a file where a folder should be");
const child = `import { cleanPrints, recorder } from ${JSON.stringify(new URL("./record.mjs", import.meta.url).href)};
cleanPrints();
await recorder({ on() {} }, { label: "x", dir: process.argv[1] }).save(null, { step: "x" });
throw new Error("cannot open " + process.argv[1]);`;
const crash = await new Promise((resolve) => {
  execFile(
    process.execPath,
    ["--input-type=module", "-e", child, path.join(odd, "blocker", "records")],
    { timeout: 20_000 },
    (error, stdout, stderr) => resolve({ code: error?.code, out: stdout + stderr }),
  );
});
assert.equal(crash.code, 1, `a crash does not fail:\n${crash.out}`);
assert.ok(!/Mary|Brien|file:/.test(crash.out), `a folder name is printed:\n${crash.out}`);
assert.match(crash.out, /record: not saved: ENOTDIR.*'records'/, `the recorder error is lost:\n${crash.out}`);
assert.match(crash.out, /cannot open records/, `the crash is lost:\n${crash.out}`);
console.log("a recorder error and a crash print file names only");

// Without a folder given, records go where CI picks them up.
const fallback = path.join(e2e, "../dist/record");
const own = `proof-default-${process.pid}`;
await recorder(ctx, { label: own }).save(p, { step: "default", problem: "stopped" });
assert.ok(fs.existsSync(path.join(fallback, `${own}-1.json`)), "the default record folder is not dist/record");
for (const end of ["png", "json"]) fs.rmSync(path.join(fallback, `${own}-1.${end}`), { force: true });
for (const workflow of ["ci.yml", "devices.yml"])
  assert.match(
    fs.readFileSync(path.join(e2e, "../../.github/workflows", workflow), "utf8"),
    /path: web\/dist\/record$/m,
    `${workflow} does not upload the record folder`,
  );
console.log("records go to the folder that CI uploads");

// A recorder that cannot record says so, and neither throws nor hangs.
await p.close();
await rec.save(p, { step: "closed", problem: "stopped", error: new Error("the first error") });
n++;
const r = read();
assert.equal(r.error, "the first error");
assert.match(r.picture, /^not recorded/);
const blocked = recorder(ctx, { label: "no", dir: path.join(dir, "proof-1.json") });
await blocked.save(p, { step: "x", problem: "y" });
console.log("a failure of the recorder keeps the first error and does not throw");

await b.close();
fs.rmSync(dir, { recursive: true, force: true });
console.log("record proof: passed");
