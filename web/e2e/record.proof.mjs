#!/usr/bin/env node
// Proof of record.mjs: one failure of each kind on a made-up page, then the record is read back.
//   node e2e/record.proof.mjs
import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { chromium } from "playwright";
import { browser } from "./browser.mjs";
import { recorder } from "./record.mjs";

// It starts browsers and stops one: it ends itself rather than hang a run.
const LIMIT_MS = Number(process.env.PROOF_LIMIT_MS) || 180_000;
setTimeout(() => {
  console.error(`record proof: not done after ${LIMIT_MS / 1000} s, giving up`);
  process.exit(1); // Playwright kills its browsers on the way out
}, LIMIT_MS).unref();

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
const lost = await failedBack(async () => {});
assert.equal(lost.answers, undefined, "a failure that is no timeout opened a tab");
assert.equal(lost.later.movedLate, false);
assert.ok(!lost.later.messages.some((m) => m.text.startsWith("e2e-saw popstate")));
const slow = await failedBack(() => p.evaluate(() => setTimeout(() => history.back(), 1500)));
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
