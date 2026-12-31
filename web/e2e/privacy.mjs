#!/usr/bin/env node
// The privacy promise, in a real browser on the built page, served like the website:
// what a learner does is only in localStorage, the page cannot send it, and Delete removes it.
import { createHash } from "node:crypto";
import fs from "node:fs";
import http from "node:http";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { browser } from "./browser.mjs";
import { cleanPrints } from "./record.mjs";

cleanPrints();

const dist = path.join(path.dirname(fileURLToPath(import.meta.url)), "../dist");
const problems = [];
const check = (ok, text) => ok || problems.push(text);
const report = () => {
  for (const m of problems) console.log(`✗ ${m}`);
  console.log(`privacy: ${problems.length} problem(s)`);
  process.exit(problems.length ? 1 : 0);
};
/** A server that writes down every request it gets. */
async function serve(answer) {
  const got = [];
  const s = http.createServer((req, res) => {
    got.push(`${req.method} ${req.url}`);
    answer(req, res);
  });
  await new Promise((r) => s.listen(0, "127.0.0.1", r));
  return { got, url: `http://127.0.0.1:${s.address().port}/`, close: () => s.close() };
}
const site = await serve((req, res) => {
  const file = path.join(dist, req.url === "/" ? "index.html" : path.basename(req.url));
  if (!fs.existsSync(file)) return res.writeHead(404).end();
  res.writeHead(200, file.endsWith(".html") ? { "content-type": "text/html" } : {}).end(fs.readFileSync(file));
});
const other = await serve((_, res) => res.writeHead(200, { "access-control-allow-origin": "*" }).end("ok"));

const b = await browser();

// The seal: the policy is exactly this, for the page's own one script and one style.
const html = fs.readFileSync(path.join(dist, "index.html"), "utf8");
const inside = (tag) => [...html.matchAll(new RegExp(`<${tag}[^>]*>([\\s\\S]*?)</${tag}>`, "g"))].map((m) => m[1]);
const hash = (tag) => `'sha256-${createHash("sha256").update(inside(tag)[0]).digest("base64")}'`;
check(inside("script").length === 1 && inside("style").length === 1, "the page needs one script and one style");
const policy = [
  "default-src 'none'",
  `script-src ${hash("script")}`,
  `style-src ${hash("style")}`,
  "img-src 'self'",
  "manifest-src 'self'",
  "connect-src https://eu.i.posthog.com/i/v0/e/",
  "form-action 'none'",
  "base-uri 'none'",
].join("; ");
const written = [...html.matchAll(/http-equiv="Content-Security-Policy" content="([^"]*)"/g)].map((m) => m[1]);
check(written.length === 1 && written[0] === policy, `the policy is not the expected one: ${written}`);
// The published page is the copy people get, so it carries the licence notices.
check(/@license React[\s\S]{0,200}Copyright \(c\)/.test(html), "the built page lost its licence notices");
// Older phones skip "width>=720px", so media queries stay as min-width and max-width.
check(!/@media[^{]*[<>]=/.test(inside("style")[0]), "the built page has a media range that older browsers skip");
// One more byte in the script and the browser refuses to run it. The unchanged page is the control.
const script = inside("script")[0];
for (const [body, runs] of [
  [html, true],
  [html.replace(script, () => `${script} `), false],
]) {
  const copy = await serve((_, res) => res.writeHead(200, { "content-type": "text/html" }).end(body));
  const page = await b.newPage();
  await page.goto(copy.url);
  // A slow machine gets long to start. A page that must not run gets a shorter, fixed wait.
  const ran = await page
    .locator("#root")
    .filter({ hasNotText: /^Loading/ })
    .waitFor({ timeout: runs ? 30_000 : 5000 })
    .then(
      () => true,
      () => false,
    );
  check(ran === runs, runs ? "the built page does not start" : "a changed script still runs");
  await page.close();
  copy.close();
}
// Stop here when the seal is wrong: the steps below would only time out and hide the reason.
if (problems.length) {
  await b.close();
  site.close();
  other.close();
  report();
}
const ctx = await b.newContext();
const p = await ctx.newPage();
p.setDefaultTimeout(8000);
const tap = (name) => {
  const by = { name, exact: true };
  return p.getByRole("button", by).or(p.getByRole("link", by)).first().click();
};
const kept = () =>
  p.evaluate(async () => ({
    local: Object.keys(localStorage).sort(),
    session: sessionStorage.length,
    cookies: document.cookie,
    databases: (await indexedDB.databases()).length,
    caches: "caches" in window ? (await caches.keys()).length : 0,
    workers: (await navigator.serviceWorker.getRegistrations()).length,
  }));

// Use the app: dates, a tick, and a running mock test.
await p.goto(site.url);
await tap("Save the dates");
await tap("Test day");
await p.locator("input[type=checkbox]").first().check();
await tap("Today");
await tap("Take a mock test");
await p.locator(".option").first().click();
const k = await kept();
check(k.local.join() === "paperbeaver-progress,paperbeaver-run", `localStorage holds: ${k.local}`);
check(
  k.session + k.databases + k.caches + k.workers === 0 && !k.cookies,
  `another store is used: ${JSON.stringify(k)}`,
);
check((await ctx.cookies()).length === 0, "a cookie is set");

const plain = site.got.filter((r) => !/^GET \/[\w.-]*$/.test(r));
check(plain.length === 0, `normal use asked the website for: ${plain.join(", ")}`);

// Code in the page tries to send the progress, to another site and to its own: the browser refuses.
for (const to of [other.url, site.url])
  await p.evaluate(async (url) => {
    const text = encodeURIComponent(localStorage.getItem("paperbeaver-progress") ?? "").slice(0, 200);
    await fetch(`${url}?leak-fetch=${text}`, { method: "POST", body: text, mode: "no-cors" }).catch(() => {});
    navigator.sendBeacon(`${url}?leak-beacon`, text);
    try {
      new WebSocket(`${url.replace("http", "ws")}?leak-socket`);
    } catch {}
    const add = (tag, set) => document.body.append(Object.assign(document.createElement(tag), set));
    add("iframe", { src: `${url}?leak-frame`, name: "leak" });
    add("script", { src: `${url}?leak-script` });
    const form = Object.assign(document.createElement("form"), { action: `${url}?leak-form`, method: "post" });
    form.target = "leak";
    document.body.append(form);
    form.submit();
  }, to);
await p.evaluate((url) => {
  new Image().src = `${url}?leak-image`;
}, other.url);
await p.waitForTimeout(500);
check(other.got.length === 0, `another site got: ${other.got.join(", ")}`);
const leaks = site.got.filter((r) => r.includes("leak") || !r.startsWith("GET "));
check(leaks.length === 0, `the website got: ${leaks.join(", ")}`);
// The control: the same server does record a request that nothing blocks.
await fetch(`${other.url}?control`);
check(other.got.at(-1) === "GET /?control", "the recording server records nothing, so this test proves nothing");

// Delete: nothing is left, also after a reload.
await p.reload();
await tap("Stop the test");
await p.waitForTimeout(600); // longer than a double tap
await tap("Stop without a score");
await p.getByText("What is saved, and how to delete it").click();
await tap("Delete my data");
await tap("Delete everything");
check((await kept()).local.length === 0, "Delete left something in localStorage");
await p.reload();
check((await kept()).local.length === 0, "the data came back after a reload");
check(await p.getByText("Set your dates").isVisible(), "the old dates are still shown");

await b.close();
site.close();
other.close();
report();
