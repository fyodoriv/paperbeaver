#!/usr/bin/env node
// The comfort budget, in a real browser on the built page: phone and desktop, light and dark.
//   node e2e/comfort.mjs                 check every view (exit 1 on a problem)
//   node e2e/comfort.mjs --shots DIR     also save a picture of each view
// Budget: no serious axe problem, no target under 44 px, no text under 14 px, no sideways
// scroll, no page error, no request to another site, and the taps each everyday job needs.
import fs from "node:fs";
import { createRequire } from "node:module";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { browser } from "./browser.mjs";
import { cleanPrints, recorder } from "./record.mjs";

const web = path.join(path.dirname(fileURLToPath(import.meta.url)), "..");
// Only record.proof.mjs sets this: 4 views, only "today" has its page, and records kept out of dist.
cleanPrints();
const proof = process.env.COMFORT_PROOF;
const page = pathToFileURL(proof ? path.join(proof, "missing.html") : path.join(web, "dist/index.html")).href;
const axe = fs.readFileSync(createRequire(import.meta.url).resolve("axe-core/axe.min.js"), "utf8");
const at = process.argv.indexOf("--shots");
const shots = at > 0 ? path.resolve(process.argv[at + 1]) : null;
if (shots) fs.mkdirSync(shots, { recursive: true });

const tap = (p, name) => {
  const by = { name, exact: typeof name === "string" };
  return p.getByRole("button", by).or(p.getByRole("link", by)).first().click();
};
/** Every view a person reaches: name and the taps from the start page. */
const VIEWS = {
  today: async () => {},
  "today with progress": async (p) => {
    await p.getByRole("button", { name: "Save the dates" }).click();
    await tap(p, "Take a mock test");
    await tap(p, "Skip");
    await finish(p);
    await tap(p, "Back to today");
  },
  "move progress": (p) => p.getByText("Sync devices", { exact: true }).click(),
  listen: async (p) => {
    await p.getByText("Play one chapter without an app").click();
    await p.locator("#listen").scrollIntoViewIfNeeded();
  },
  "your data": async (p) => {
    await p.getByText("What is saved, and how to delete it").click();
    await tap(p, "Delete my data");
  },
  practice: (p) => tap(p, "Practice"),
  "open test on a view": async (p) => {
    await tap(p, "Take a mock test");
    await p.goBack();
  },
  "test day": (p) => tap(p, "Test day"),
  paperwork: (p) => tap(p, "Paperwork"),
  "one checklist": async (p) => {
    await tap(p, "Paperwork");
    await tap(p, /passport/i);
    await p.locator("summary").first().click();
  },
  question: (p) => tap(p, "Start today’s questions"),
  "wrong answer": async (p) => {
    await tap(p, "Practice");
    await tap(p, /Regions and provinces/);
    await answer(p, false);
  },
  "right answer": async (p) => {
    await tap(p, "Practice");
    await tap(p, /Canada’s history/);
    await answer(p, true);
  },
  "mock test": (p) => tap(p, "Take a mock test"),
  "stop question": async (p) => {
    await tap(p, "Take a mock test");
    await tap(p, "Stop the test");
  },
  result: async (p) => {
    await tap(p, "Take a mock test");
    await p.locator(".option").first().click();
    await finish(p);
  },
};
const BANK = fs
  .readdirSync(path.join(web, "src/exam/questions"))
  .flatMap((f) => JSON.parse(fs.readFileSync(path.join(web, "src/exam/questions", f), "utf8")));
async function answer(p, right) {
  const text = await p.locator(".question").textContent();
  const q = BANK.find((x) => x.q === text);
  await p
    .locator(".option")
    .filter({ has: p.getByText(q.answers[right ? 0 : 1], { exact: true }) })
    .click();
}
async function finish(p) {
  while (await p.getByRole("button", { name: /^(Skip|Next)$/ }).count())
    await p.getByRole("button", { name: /^(Skip|Next)$/ }).click();
  await tap(p, "Finish");
  await p.waitForTimeout(600); // longer than a double tap
  await tap(p, "Finish and see the score");
}

/** Runs in the page: what breaks the budget. */
function audit() {
  const out = [];
  const seen = (e) => {
    const r = e.getBoundingClientRect();
    return r.width > 0 && r.height > 0 && getComputedStyle(e).visibility !== "hidden";
  };
  const name = (e) => `${e.tagName.toLowerCase()} "${(e.textContent || e.id).trim().slice(0, 40)}"`;
  for (const e of document.querySelectorAll("button, a, input, summary")) {
    if (!seen(e)) continue;
    const box = (["checkbox", "radio"].includes(e.type) ? e.closest("label") : e).getBoundingClientRect();
    // A link inside a sentence needs the height only (WCAG 2.5.8 exempts it).
    if (box.height < 43.5 || (e.tagName !== "A" && box.width < 43.5))
      out.push(`target ${Math.round(box.width)}x${Math.round(box.height)}: ${name(e)}`);
  }
  for (const e of document.querySelectorAll("body *")) {
    const text = [...e.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim());
    if (text && seen(e) && !e.closest("svg") && Number.parseFloat(getComputedStyle(e).fontSize) < 14)
      out.push(`text under 14 px: ${name(e)}`);
    if (text && seen(e) && e.getBoundingClientRect().right > innerWidth + 1) out.push(`runs off the side: ${name(e)}`);
  }
  if (document.documentElement.scrollWidth > innerWidth) out.push("the page scrolls sideways");
  // biome-ignore lint/performance/useDomNodeTextContent: innerText reads only what a person sees
  if (/\b\d{4}-\d{2}-\d{2}\b/.test(document.body.innerText)) out.push("a raw date is shown");
  return out;
}

const b = await browser();
const problems = [];
let checked = 0;
const tally = { saved: 0 }; // one limit of records for all the screens
const SCREENS = { phone: { width: 360, height: 740 }, desktop: { width: 1280, height: 800 } };
for (const [screen, viewport] of Object.entries(SCREENS))
  for (const colorScheme of ["light", "dark"])
    for (const [name, go] of Object.entries(VIEWS).slice(0, proof ? 4 : undefined)) {
      const ctx = await b.newContext({ viewport, colorScheme, reducedMotion: "reduce", hasTouch: screen === "phone" });
      const label = `comfort-${name.replace(/\W+/g, "-")}-${screen}-${colorScheme}`;
      const rec = recorder(ctx, { label, dir: proof, tally });
      await rec.ready();
      const p = await ctx.newPage();
      const say = (m) => problems.push(`${name}, ${screen}, ${colorScheme}: ${m}`);
      p.on("pageerror", (e) => say(`page error: ${e.message}`));
      p.on("request", (r) => /^https?:/.test(r.url()) && say(`request to ${r.url()}`));
      p.setDefaultTimeout(8000);
      try {
        await p.goto(proof && name === "today" ? pathToFileURL(path.join(proof, "ok.html")).href : page);
        await go(p);
        await p.waitForTimeout(250);
        for (const m of await p.evaluate(audit)) say(m);
        await p.evaluate(axe); // a script tag would be refused: the page runs only its own script
        const r = await p.evaluate(() =>
          window.axe.run(document, { runOnly: ["wcag2a", "wcag2aa", "wcag21aa", "wcag22aa"] }),
        );
        for (const v of r.violations.filter((x) => ["serious", "critical"].includes(x.impact)))
          say(`axe ${v.id}: ${v.nodes[0].target} (${v.nodes.length}) ${v.nodes[0].any[0]?.message ?? ""}`);
        if (shots)
          await p.screenshot({ path: path.join(shots, `${name.replace(/ /g, "-")}-${screen}-${colorScheme}.png`) });
      } catch (e) {
        say(`did not open: ${e.message.split("\n")[0]}`);
        // The first line does not say what the step waited for: the whole call log does.
        console.log(`${name}, ${screen}, ${colorScheme}:\n${e.message}`);
        const asked = await p
          .locator(".question")
          .textContent({ timeout: 1000 })
          .catch(() => "none on screen, or the page is silent");
        console.log(`question: ${asked}`);
        await rec.save(p, { step: name, problem: "did not open", error: e });
      }
      checked++;
      await ctx.close();
    }

try {
  // Taps from the start page: study 1, mock test 1, one topic 2, one checklist 2 (VIEWS above uses these paths).
  const ctx = await b.newContext({ viewport: SCREENS.phone });
  const p = await ctx.newPage();
  await p.goto(page);
  for (const n of ["Start today’s questions", "Take a mock test"]) {
    const box = await p.getByRole("button", { name: n }).boundingBox();
    if (!box || box.y + box.height > SCREENS.phone.height - 60) problems.push(`"${n}" is below the first phone screen`);
  }
  // Hover, press and focus change a button, and the change is not instant.
  const btn = p.getByRole("button", { name: "Take a mock test" });
  const look = () =>
    btn.evaluate((e) =>
      ((c) => [c.backgroundColor, c.borderColor, c.filter, c.outlineStyle].join())(getComputedStyle(e)),
    );
  const rest = await look();
  if ((await btn.evaluate((e) => getComputedStyle(e).transitionDuration)).startsWith("0s"))
    problems.push("a button has no transition");
  await btn.hover();
  await p.waitForTimeout(250);
  const hover = await look();
  await p.mouse.down();
  await p.waitForTimeout(250);
  const pressed = await look();
  if (hover === rest) problems.push("hover changes nothing");
  if (pressed === hover) problems.push("press changes nothing");
  // Windows high contrast drops our colours: a picked answer must still look different.
  const high = await (await b.newContext({ viewport: SCREENS.desktop, forcedColors: "active" })).newPage();
  await high.goto(page);
  await tap(high, "Take a mock test");
  await high.locator(".option").nth(1).click();
  const lines = await high.$$eval(".option", (all) => all.map((e) => getComputedStyle(e).outlineStyle));
  if (lines[1] === "none" || lines[0] !== "none") problems.push(`high contrast: a picked answer has no line: ${lines}`);
} catch (e) {
  problems.push(`taps and buttons: not checked: ${e.message.split("\n")[0]}`);
}
await b.close();

for (const m of problems) console.log(`✗ ${m}`);
console.log(`${checked} screens checked, ${problems.length} problem(s)`);
process.exit(problems.length ? 1 : 0);
