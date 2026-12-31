#!/usr/bin/env node
// The steps of navigation.mjs in Chrome on a connected Android phone or emulator (adb), with the
// phone's own Back button. CI runs it on an emulator (.github/workflows/devices.yml).
// It starts Chrome with adb and joins over the debug port: Playwright's own Android launch hangs
// on Android 16.
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import { chromium } from "playwright";
import { site } from "./browser.mjs";
import { checkNavigation } from "./navigation-steps.mjs";
import { cleanPrints } from "./record.mjs";

cleanPrints();

const PORT = 8137;
const DEBUG = 9333;
const SHOT = "dist/android.png";
const adb = (...args) => execFileSync("adb", args, { maxBuffer: 64e6, timeout: 60_000 });
const shell = (line) => adb("shell", line).toString().trim();
const shot = () => fs.writeFileSync(SHOT, adb("exec-out", "screencap", "-p"));
const wait = (ms) => new Promise((r) => setTimeout(r, ms));

/** The processor time Chrome has used, all its processes, in hundredths of a second. */
const chromeTicks = () =>
  shell(
    "for p in $(ps -A -o PID,NAME | grep com.android.chrome | awk '{print $1}'); do cat /proc/$p/stat 2>/dev/null; done; true",
  )
    .split("\n")
    .reduce((sum, line) => {
      // After the name in brackets: the 12th and 13th fields are the time in the program and in the system.
      const f = line.slice(line.lastIndexOf(")") + 2).split(" ");
      return sum + (Number(f[11]) || 0) + (Number(f[12]) || 0);
    }, 0);

/**
 * The first tap once timed out after a cold start (issue #37). Before it: Chrome's window has the
 * focus (no first-run screen or box in front), the page has loaded and draws, and Chrome's first
 * work is over: it uses under 30 % of one processor for 3 seconds in a row. After 60 seconds it
 * goes on and says so: the steps still judge the page.
 */
async function ready(p) {
  const start = Date.now();
  let quiet = 0;
  let seen = {};
  let ticks = chromeTicks();
  let at = Date.now();
  while (quiet < 3 && Date.now() - start < 60_000) {
    await wait(1000);
    const now = chromeTicks();
    const busy = Math.round((now - ticks) / ((Date.now() - at) / 1000));
    ticks = now;
    at = Date.now();
    const front = /mCurrentFocus=.*com\.android\.chrome\/(?!.*(firstrun|FirstRun))/.test(shell("dumpsys window"));
    const drawn = await p
      .evaluate(
        () =>
          new Promise((done) => {
            const loaded = document.readyState === "complete" && document.visibilityState === "visible";
            requestAnimationFrame(() => requestAnimationFrame(() => done(loaded)));
            setTimeout(() => done(false), 2000);
          }),
      )
      .catch(() => false);
    seen = { front, drawn, busy: `${busy} %` };
    quiet = front && drawn && now > 0 && busy < 30 ? quiet + 1 : 0;
  }
  const took = Math.round((Date.now() - start) / 1000);
  console.log(`${quiet < 3 ? "not ready" : "ready"} after ${took} s: ${JSON.stringify(seen)}`);
}
const LIMIT = setTimeout(() => {
  shot();
  console.log(`android: stopped after 10 minutes, see ${SHOT}`);
  process.exit(1);
}, 600_000);

const chrome = shell("dumpsys package com.android.chrome").match(/versionName=(\S+)/)?.[1];
console.log(
  `${shell("getprop ro.product.model")}, Android ${shell("getprop ro.build.version.release")}, Chrome ${chrome}`,
);
const web = await site(PORT);
adb("reverse", `tcp:${PORT}`, `tcp:${PORT}`);
adb("forward", `tcp:${DEBUG}`, "localabstract:chrome_devtools_remote");
// Without this Chrome shows its welcome pages first.
shell("am set-debug-app --persistent com.android.chrome");
shell("echo '_ --disable-fre --no-default-browser-check --no-first-run' > /data/local/tmp/chrome-command-line");
// Else Chrome asks about notifications in a box of its own, and that box takes the first Back.
shell("pm grant com.android.chrome android.permission.POST_NOTIFICATIONS");
shell("am force-stop com.android.chrome");
shell(`am start -a android.intent.action.VIEW -d ${web.url} com.android.chrome`);

let b;
for (let i = 0; !b && i < 30; i++) {
  await wait(2000);
  try {
    console.log((await (await fetch(`http://127.0.0.1:${DEBUG}/json/version`)).json()).Browser);
    b = await chromium.connectOverCDP(`http://127.0.0.1:${DEBUG}`, { timeout: 60_000 });
  } catch (e) {
    console.log(`waiting for Chrome: ${e.message.split("\n")[0]}`);
  }
}
if (!b) {
  shot();
  console.log("Chrome did not open its debug port");
  process.exit(1);
}
console.log("joined Chrome");
// In a tab of its own: the tab that `am start` opened is not always listed yet.
// A broken wait must not stop the steps: they are the check.
try {
  const p = await b.contexts()[0].newPage();
  await p.goto(web.url);
  await ready(p);
  await p.close();
} catch (e) {
  console.log(`not ready: ${e.message.split("\n")[0]}`);
}
const pressBack = async () => void shell("input keyevent KEYCODE_BACK");
const r = await checkNavigation(b.contexts()[0], web.url, {
  desktop: false,
  pressBack,
  say: console.log,
  label: "android",
  shot: () => adb("exec-out", "screencap", "-p"),
});
shot();
clearTimeout(LIMIT);
for (const m of r.problems) console.log(`✗ android: ${m}`);
console.log(`android: ${r.checks} checks, ${r.problems.length} problem(s)`);
process.exit(r.problems.length ? 1 : 0);
