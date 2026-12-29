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

const PORT = 8137;
const DEBUG = 9333;
const SHOT = "dist/android.png";
const adb = (...args) => execFileSync("adb", args, { maxBuffer: 64e6, timeout: 60_000 });
const shell = (line) => adb("shell", line).toString().trim();
const shot = () => fs.writeFileSync(SHOT, adb("exec-out", "screencap", "-p"));
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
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
const pressBack = async () => void shell("input keyevent KEYCODE_BACK");
const r = await checkNavigation(b.contexts()[0], web.url, { desktop: false, pressBack, say: console.log });
shot();
clearTimeout(LIMIT);
for (const m of r.problems) console.log(`✗ android: ${m}`);
console.log(`android: ${r.checks} checks, ${r.problems.length} problem(s)`);
process.exit(r.problems.length ? 1 : 0);
