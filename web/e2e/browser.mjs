import { chromium } from "playwright";

/** Playwright's own browser, else Chrome. */
export async function browser() {
  const args = ["--use-mock-keychain", "--password-store=basic"];
  for (const o of [{}, { channel: "chrome" }]) {
    try {
      return await chromium.launch({ ...o, args });
    } catch (e) {
      if (o.channel) throw e;
    }
  }
}
