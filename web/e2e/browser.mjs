import fs from "node:fs";
import http from "node:http";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { chromium, firefox, webkit } from "playwright";

/** Playwright's own browser, else Chrome. With a name: firefox, webkit (the engine of Safari), or an installed one (msedge, chrome). */
export async function browser(name) {
  if (name === "firefox") return firefox.launch();
  if (name === "webkit") return webkit.launch();
  const args = ["--use-mock-keychain", "--password-store=basic"];
  if (name) return chromium.launch({ channel: name, args });
  for (const o of [{}, { channel: "chrome" }]) {
    try {
      return await chromium.launch({ ...o, args });
    } catch (e) {
      if (o.channel) throw e;
    }
  }
}

const TYPES = {
  ".html": "text/html",
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".webmanifest": "application/json",
};
/** The built page, served like the website. */
export async function site(port = 0) {
  const dist = path.join(path.dirname(fileURLToPath(import.meta.url)), "../dist");
  const s = http.createServer((req, res) => {
    const file = path.join(dist, req.url === "/" ? "index.html" : path.basename(req.url));
    if (!fs.existsSync(file)) return res.writeHead(404).end();
    res.writeHead(200, { "content-type": TYPES[path.extname(file)] ?? "text/plain" }).end(fs.readFileSync(file));
  });
  await new Promise((r) => s.listen(port, "127.0.0.1", r));
  return { url: `http://127.0.0.1:${s.address().port}/`, close: () => s.close() };
}
