#!/usr/bin/env node
// Moving around, in a real browser on the built page, served like the website: every view by tap,
// Back, Forward, reload, direct link, wrong link, new tab and keyboard.
//   node e2e/navigation.mjs                        an Android phone and a desktop window
//   BROWSERS=msedge,chrome,firefox node e2e/...    the same on these installed browsers
import { devices } from "playwright";
import { browser, site } from "./browser.mjs";
import { checkNavigation } from "./navigation-steps.mjs";
import { cleanPrints } from "./record.mjs";

cleanPrints();

const names = (process.env.BROWSERS ?? "").split(",").filter(Boolean);
const web = await site();
const problems = [];
let checks = 0;
for (const name of names.length ? names : [undefined]) {
  const b = await browser(name);
  const { defaultBrowserType, ...android } = devices[name === "webkit" ? "iPhone 15" : "Pixel 7"];
  // Firefox has no phone mode in Playwright: a narrow window there.
  const phone = name === "firefox" ? { viewport: { width: 412, height: 839 } } : android;
  for (const [screen, options] of Object.entries({ phone, desktop: { viewport: { width: 1280, height: 800 } } })) {
    const ctx = await b.newContext({ ...options, reducedMotion: "reduce" });
    const r = await checkNavigation(ctx, web.url, {
      desktop: screen === "desktop",
      label: `${name ?? "chromium"}-${screen}`,
    });
    checks += r.checks;
    problems.push(...r.problems.map((m) => `${name ?? "chromium"} ${screen}: ${m}`));
    await ctx.close();
  }
  await b.close();
}
web.close();
for (const m of problems) console.log(`✗ ${m}`);
console.log(`navigation: ${checks} checks, ${problems.length} problem(s)`);
process.exit(problems.length ? 1 : 0);
