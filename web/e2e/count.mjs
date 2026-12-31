#!/usr/bin/env node
// The anonymous counts, in a real browser, on the public address (played from dist, nothing goes online):
// the exact bytes that leave, what never leaves, and each way to say no.
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { browser } from "./browser.mjs";
import { cleanPrints } from "./record.mjs";

cleanPrints();

const dist = path.join(path.dirname(fileURLToPath(import.meta.url)), "../dist");
const SITE = "https://fyodoriv.github.io/paperbeaver/";
const problems = [];
let checks = 0;
const check = (ok, text) => {
  checks++;
  if (!ok) problems.push(text);
};
const questions = path.join(dist, "../src/exam/questions");
const answers = new Map(
  fs
    .readdirSync(questions)
    .flatMap((f) => JSON.parse(fs.readFileSync(path.join(questions, f), "utf8")))
    .map((q) => [q.id, q.answers[0]]),
);
const b = await browser();

/**
 * Waits until `n` counts have arrived, at most 8 seconds: the check after it reports a missing one.
 * A count that is still on its way when the page reloads never reaches this test's stand-in server
 * (a real browser does send it: `keepalive`).
 */
async function arrived(sent, n) {
  for (let i = 0; i < 160 && sent.length < n; i++) await new Promise((r) => setTimeout(r, 50));
}

/**
 * A new visitor. `init` runs in the page before the app. Robots are not counted, so this one hides
 * that it is one. `counts`: how many counts the first load sends.
 */
async function visitor({ init = () => {}, watch = () => {}, robot = false, site = SITE, counts = 0 } = {}) {
  const ctx = await b.newContext({ serviceWorkers: "block" });
  const sent = [];
  await ctx.route("**/*", async (route) => {
    const r = route.request();
    if (r.url().startsWith(site)) {
      const file = path.join(dist, path.basename(new URL(r.url()).pathname.replace(/\/$/, "/index.html")));
      return fs.existsSync(file) ? route.fulfill({ path: file }) : route.fulfill({ status: 404 });
    }
    const one = { url: r.url(), method: r.method(), body: r.postData(), headers: await r.allHeaders() };
    sent.push(one);
    all.push(one);
    return route.fulfill({ status: 200, headers: { "access-control-allow-origin": "*" }, body: "{}" });
  });
  if (!robot) await ctx.addInitScript(() => Object.defineProperty(navigator, "webdriver", { get: () => false }));
  await ctx.addInitScript(init);
  const p = await ctx.newPage();
  p.setDefaultTimeout(8000);
  watch(p);
  /** Loads the page twice. `expect`: the counts that have arrived after the first load. */
  const open = async (expect = 0) => {
    await p.goto(site);
    await arrived(sent, expect);
    await p.reload();
    await p.getByRole("heading", { level: 1 }).waitFor();
    await p.waitForTimeout(300);
  };
  await open(counts);
  return { ctx, p, sent, open };
}
/** Every count of every visitor, checked field by field at the end. */
const all = [];
const names = (sent) => sent.map((r) => JSON.parse(r.body).event).join(",");

/** A whole mock test: the one thing that would send a count in every state of the browser. */
async function mock(p) {
  await p.getByRole("button", { name: "Take a mock test" }).click();
  await p.locator(".option").first().click();
  for (let i = 1; i < 20; i++) await p.getByRole("button", { name: /^(Next|Skip)$/ }).click();
  await p.getByRole("button", { name: "Finish", exact: true }).click();
  await p.waitForTimeout(600); // longer than a double tap
  await p.getByRole("button", { name: "Finish and see the score" }).click();
  await p.waitForTimeout(300);
  await p.getByRole("button", { name: "Back to today" }).click();
}
const box = (p) => p.getByRole("checkbox", { name: "Count my visits anonymously" });

// One visit, two page loads, one finished mock test with an answer, a date and a place saved.
// `lasts`: whether each count was sent so that it outlives the page (a reload would else lose it).
const lasts = [];
const v = await visitor({
  counts: 1,
  init: () => {
    const real = window.fetch;
    window.fetch = (url, o) => {
      console.log(`keepalive ${o?.keepalive === true}`);
      return real(url, o);
    };
  },
  watch: (p) => p.on("console", (m) => m.text().startsWith("keepalive ") && lasts.push(m.text())),
});
check(names(v.sent) === "paperbeaver.visit", `two loads on one day sent: ${names(v.sent) || "nothing"}`);
await v.p.getByRole("button", { name: "Save the dates" }).click();
await v.p.locator("input[name^=place], input[id^=place-]").first().check();
await mock(v.p);
await arrived(v.sent, 2);
check(names(v.sent) === "paperbeaver.visit,paperbeaver.mock", `a mock test sent: ${names(v.sent)}`);
const kept = await v.p.evaluate(() => localStorage.getItem("paperbeaver-count"));
check(!v.sent.some((r) => kept.includes(JSON.parse(r.body).distinct_id)), "the random number was saved");

// A finished practice round, cut to one question, sends one count with nothing in it.
await v.p.getByRole("button", { name: /^Start today/ }).click();
await v.p.evaluate(() => {
  const run = JSON.parse(localStorage.getItem("paperbeaver-run"));
  localStorage.setItem("paperbeaver-run", JSON.stringify({ ...run, items: run.items.slice(0, 1) }));
});
await v.p.reload();
const finish = v.p.getByRole("button", { name: "Finish", exact: true });
// The choices are shuffled: click the right one, so this one question ends the round.
const item = await v.p.evaluate(() => JSON.parse(localStorage.getItem("paperbeaver-run")).items[0]);
await v.p
  .locator(".option")
  .nth(item.options.indexOf(answers.get(item.id)))
  .click();
await finish.click();
await arrived(v.sent, 3);
await v.p.waitForTimeout(500); // a second count for one round would be here by now
check(
  names(v.sent) === "paperbeaver.visit,paperbeaver.mock,paperbeaver.practice",
  `after a practice round: ${names(v.sent)}`,
);
check(lasts.length === 3 && lasts.every((l) => l === "keepalive true"), `counts that a reload can lose: ${lasts}`);

// The next day counts as a visit again, not as a new visitor.
await v.p.evaluate(() => localStorage.setItem("paperbeaver-count", JSON.stringify({ day: "2020-01-01" })));
await v.open(v.sent.length + 1);
check(JSON.parse(v.sent.at(-1).body).properties.seen === "again", "a later day is not counted as a return");

// "Off" stops all of it, stays after a reload, and Delete keeps the "no".
const before = v.sent.length;
const tab = await v.ctx.newPage();
await tab.goto(SITE);
await box(tab).waitFor();
await box(v.p).uncheck();
await tab.waitForTimeout(300);
check(!(await box(tab).isChecked()), "another open tab still shows the counting as on");
await tab.close();
await mock(v.p);
await v.open();
await mock(v.p);
await v.p.getByText("What is saved, and how to delete it").click();
await v.p.getByRole("button", { name: "Delete my data" }).click();
await v.p.getByRole("button", { name: "Delete everything" }).click();
await v.open();
check(v.sent.length === before, "it counted after the learner said no");
check(!(await box(v.p).isChecked()), "Delete turned it on");

// Off and on again on one day is still one visit. Delete forgets the day, so the next visit is a first one.
const w = await visitor({ counts: 1 });
await box(w.p).uncheck();
await box(w.p).check();
await w.open();
check(names(w.sent) === "paperbeaver.visit", `off and on again sent: ${names(w.sent)}`);
await w.p.getByText("What is saved, and how to delete it").click();
await w.p.getByRole("button", { name: "Delete my data" }).click();
await w.p.getByRole("button", { name: "Delete everything" }).click();
await w.open(2);
check(w.sent.length === 2 && JSON.parse(w.sent[1].body).properties.seen === "first", "after Delete: not a first visit");

// The page's own policy stops every other address, on the same server too.
const reached = w.sent.length;
for (const to of ["https://example.com/", "https://eu.i.posthog.com/e/", "https://us.i.posthog.com/i/v0/e/"]) {
  const got = await w.p.evaluate(
    (u) =>
      fetch(u, { method: "POST", body: "x" }).then(
        () => "sent",
        () => "stopped",
      ),
    to,
  );
  check(got === "stopped", `the page could send to ${to}`);
}
check(w.sent.length === reached, "a request to another address left the page");
// Those tries are reported above; they are not counts.
all.splice(0, all.length, ...all.filter((r) => r.body !== "x"));

// The browser says "do not track", or cannot save a "no": nothing is sent, and the page says so.
for (const [name, init, says] of [
  [
    "Do Not Track",
    () => Object.defineProperty(navigator, "doNotTrack", { get: () => "1" }),
    "asks websites not to track",
  ],
  [
    "Global Privacy Control",
    () => Object.defineProperty(navigator, "globalPrivacyControl", { get: () => true }),
    "asks websites not to track",
  ],
  [
    "Storage blocked",
    () => {
      Storage.prototype.setItem = () => {
        throw new DOMException("blocked", "QuotaExceededError");
      };
    },
    "cannot save a choice",
  ],
]) {
  const x = await visitor({ init });
  check(await x.p.getByText(says).isVisible(), `${name}: the page does not say so`);
  await mock(x.p);
  check(x.sent.length === 0, `${name}: sent ${names(x.sent)}`);
  await x.ctx.close();
}
const robot = await visitor({ robot: true });
await mock(robot.p);
check(robot.sent.length === 0, "a test robot was counted");
const copy = await visitor({ site: "https://copy.example.com/" });
await mock(copy.p);
check(copy.sent.length === 0, "a copy of the page on another address was counted");

// Every count that any visitor above sent, field by field.
check(all.length > 5, `only ${all.length} counts to look at`);
const ids = new Set();
for (const r of all) {
  const { api_key, distinct_id, event, properties, ...rest } = JSON.parse(r.body);
  ids.add(distinct_id);
  check(r.url === "https://eu.i.posthog.com/i/v0/e/" && r.method === "POST", `sent to ${r.method} ${r.url}`);
  check(
    /^phc_\w+$/.test(api_key) && /^[0-9a-f-]{36}$/.test(distinct_id),
    "the key or the random number has a new shape",
  );
  check(Object.keys(rest).length === 0, `extra fields: ${Object.keys(rest)}`);
  const { seen, ...others } = properties;
  check(
    event === "paperbeaver.visit" ? ["first", "again"].includes(seen) : seen === undefined,
    `${event} sent seen: ${seen}`,
  );
  const want = { $process_person_profile: false, $geoip_disable: true };
  check(JSON.stringify(others) === JSON.stringify(want), `${event} sent ${JSON.stringify(properties)}`);
  check(!r.headers.cookie && !r.headers.referer, "a cookie or the page address was sent");
  const own = Object.keys(r.headers).filter(
    (h) => !/^(sec-|accept|user-agent$|origin$|content-type$|content-length$)/.test(h),
  );
  check(own.length === 0, `extra headers: ${own}`);
}
check(ids.size === all.length, "two counts have the same number, so they can be linked");

// The counter is down: the page works and shows no error.
const down = await b.newContext();
await down.route("**/*", (r) =>
  r.request().url().startsWith(SITE) ? r.fulfill({ path: path.join(dist, "index.html") }) : r.abort(),
);
await down.addInitScript(() => Object.defineProperty(navigator, "webdriver", { get: () => false }));
const d = await down.newPage();
const errors = [];
d.on("pageerror", (e) => errors.push(e.message));
await d.goto(SITE);
await d.getByRole("button", { name: "Take a mock test" }).click();
check(errors.length === 0 && (await d.getByRole("timer").isVisible()), `the counter is down: ${errors.join()}`);

await b.close();
for (const m of problems) console.log(`✗ ${m}`);
console.log(`counts: ${checks} checks, ${problems.length} problem(s)`);
process.exit(problems.length ? 1 : 0);
