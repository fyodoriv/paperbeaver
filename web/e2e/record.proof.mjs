#!/usr/bin/env node
// Proof of record.mjs: one failure of each kind on a made-up page, then the record is read back.
//   node e2e/record.proof.mjs
import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { browser } from "./browser.mjs";
import { recorder } from "./record.mjs";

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
assert.equal(lost.later.movedLate, false);
assert.ok(!lost.later.messages.some((m) => m.text.startsWith("e2e-saw popstate")));
const slow = await failedBack(() => p.evaluate(() => setTimeout(() => history.back(), 1500)));
assert.equal(slow.later.movedLate, true);
const saw = slow.later.messages.find((m) => m.text.startsWith("e2e-saw popstate"));
const pageTime = Number(saw.text.split(" ")[2]);
assert.ok(pageTime - slow.presses[0].sentAt >= 1000, "the page time of the press is not late");
console.log("Back: a lost press and a slow page look different, with both times");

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
