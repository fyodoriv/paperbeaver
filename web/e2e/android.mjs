#!/usr/bin/env node
// The steps of navigation.mjs in Chrome on a connected Android phone or emulator (adb), with the
// phone's own Back button. CI runs it on an emulator (.github/workflows/devices.yml).
import { execFileSync } from "node:child_process";
import { _android } from "playwright";
import { site } from "./browser.mjs";
import { checkNavigation } from "./navigation-steps.mjs";

const PORT = 8137;
const [device] = await _android.devices();
if (!device) {
  console.log("No Android phone or emulator found. Connect one and check it with: adb devices");
  process.exit(1);
}
const web = await site(PORT);
execFileSync("adb", ["-s", device.serial(), "reverse", `tcp:${PORT}`, `tcp:${PORT}`]);
const chrome = String(await device.shell("dumpsys package com.android.chrome")).match(/versionName=(\S+)/)?.[1];
console.log(
  `${device.model()}, Android ${String(await device.shell("getprop ro.build.version.release")).trim()}, Chrome ${chrome}`,
);
const ctx = await device.launchBrowser();
const pressBack = () => device.shell("input keyevent KEYCODE_BACK");
const r = await checkNavigation(ctx, web.url, { desktop: false, pressBack });
await device.screenshot({ path: "dist/android.png" });
await ctx.close();
await device.close();
web.close();
for (const m of r.problems) console.log(`✗ android: ${m}`);
console.log(`android: ${r.checks} checks, ${r.problems.length} problem(s)`);
process.exit(r.problems.length ? 1 : 0);
