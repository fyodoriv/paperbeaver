#!/usr/bin/env node
// Draws the podcast pictures: one cover and one picture per chapter, 1600 x 1600 JPEG.
// Apple Podcasts wants 1400 to 3000 px. The website build runs this; the pictures are not in git.
//   node web/art/make-art.mjs OUT_DIR
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { browser } from "../e2e/browser.mjs";

const web = path.join(path.dirname(fileURLToPath(import.meta.url)), "..");
const out = path.resolve(process.argv[2] ?? path.join(web, "dist/art"));
const { chapters } = JSON.parse(fs.readFileSync(path.join(web, "src/exam/audio.json"), "utf8"));
const beaver = fs.readFileSync(path.join(web, "public/icon.svg"), "utf8").replace(/rx="112"/, 'rx="0"');

const W = 'fill="none" stroke="#fff" stroke-width="5" stroke-linecap="round" stroke-linejoin="round"';
/** One simple drawing per chapter, on a 100 x 100 board: colour, then shapes. */
const MARKS = {
  "02": ["#8c1c33", `<path ${W} d="M38 88V44M38 50V20a6 6 0 0 1 12 0v24M50 44V14a6 6 0 0 1 12 0v30M62 46V22a6 6 0 0 1 12 0v40q0 26-24 26H38L22 62a6 6 0 0 1 10-7l6 8"/>`],
  "03": ["#1b6073", `<path ${W} d="M14 26h72v50H14zM14 28l36 28 36-28"/>`],
  "04": ["#2f6b4f", `<path ${W} d="M24 12h40l14 14v62H24zM36 42h30M36 56h30M36 70l6 6 12-13"/>`],
  "05": ["#5a3a78", `<path ${W} d="M50 14v72M32 86h36M20 28h60M20 28L8 58h24zM80 28L68 58h24zM8 58q12 14 24 0M68 58q12 14 24 0"/>`],
  "06": ["#a3541c", `<g ${W}><circle cx="50" cy="30" r="13"/><circle cx="20" cy="40" r="9"/><circle cx="80" cy="40" r="9"/><path d="M26 84q0-30 24-30t24 30M6 78q0-20 14-20M94 78q0-20-14-20"/></g>`],
  "07": ["#74461f", `<path ${W} d="M8 62h84q-8 24-28 24H34Q14 86 8 62zM50 62V10M50 14q30 14 0 40M50 20q-26 12 0 34"/>`],
  "08": ["#17556b", `<path ${W} d="M14 88V46h20v42M34 88V22h24v66M58 88V38h26v50M8 88h84M42 34h8M42 48h8M42 62h8M67 52h8M67 66h8"/>`],
  "09": ["#6b1f2a", `<path ${W} d="M8 88h84M16 88V56h68v32M40 56V32h20v24M40 32l10-22 10 22M30 68v20M50 68v20M70 68v20"/>`],
  "10": ["#2b4f8a", `<path ${W} d="M12 50h76v38H12zM34 50V14h32v36M42 28l6 7 11-14M36 62h28"/>`],
  "11": ["#3b3f63", `<path ${W} d="M22 30l22-20 24 24-22 20zM56 44l32 32-9 9-32-32M12 88h42M18 88v-8h30v8"/>`],
  12: ["#b0182f", `<path fill="#fff" d="M50 8l8 16 10-6-4 22 12-12 3 9 13-3-5 14 6 5-22 18 3 9-21-4v18h-6V76l-21 4 3-9L7 53l6-5-5-14 13 3 3-9 12 12-4-22 10 6z"/>`],
  13: ["#22684a", `<path ${W} d="M10 88h80M14 88V50l20 12V50l20 12V50l20 12v26M78 88V20h10v68M26 74h6M44 74h6M62 74h6"/>`],
  14: ["#1d6a80", `<path ${W} d="M6 82l28-48 16 26 12-18 32 40zM26 48l8 6 8-6"/><circle cx="72" cy="22" r="9" ${W}/>`],
  15: ["#7a4b12", `<path ${W} d="M12 16h76v52H46L28 86V68H12zM40 36q0-10 10-10t10 9-10 11M50 56v1"/>`],
};
const css = `*{margin:0;box-sizing:border-box}body{width:1600px;height:1600px;color:#fff;font-family:"Avenir Next",Avenir,"Helvetica Neue",Arial,sans-serif;font-weight:700;overflow:hidden}
main{position:relative;width:1600px;height:1600px;padding:120px;display:flex;flex-direction:column}
h1{line-height:1.05;text-wrap:balance;letter-spacing:-.01em}p{font-weight:600}
.cover{background:#0f4757;align-items:center;text-align:center;padding-top:90px}.cover svg{width:820px;height:820px}.cover h1{font-size:208px}.cover p{font-size:84px;margin-top:36px}
.ep svg.mark{width:720px;height:720px;margin:20px 0 auto}.ep h1{font-size:164px}.ep p{font-size:68px;opacity:.95;margin-bottom:28px}
.ep .b{position:absolute;right:90px;top:90px;width:250px;height:250px;border-radius:56px;overflow:hidden}.ep .b svg{width:250px;height:250px}`;
const page = (body) => `<!doctype html><meta charset="utf-8"><style>${css}</style>${body}`;
const text = (s) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;");
const pictures = {
  cover: page(`<main class="cover">${beaver}<h1>Discover Canada</h1><p>Citizenship test audio book</p></main>`),
};
for (const [i, c] of chapters.entries()) {
  const id = c.file.slice(0, 2);
  const mark = MARKS[id];
  if (!mark) throw new Error(`no drawing for chapter ${id}`);
  pictures[id] = page(
    `<main class="ep" style="background:${mark[0]}"><div class="b">${beaver}</div><svg class="mark" viewBox="0 0 100 100">${mark[1]}</svg><p>Chapter ${i + 1}</p><h1>${text(c.title)}</h1></main>`,
  );
}

fs.mkdirSync(out, { recursive: true });
const b = await browser();
const p = await b.newPage({ viewport: { width: 1600, height: 1600 } });
for (const [name, html] of Object.entries(pictures)) {
  await p.setContent(html);
  const bad = await p.evaluate(() => {
    const h = document.querySelector("h1").getBoundingClientRect();
    const m = document.querySelector("main");
    return h.bottom > 1520 || h.right > 1520 || m.scrollHeight > 1600 || m.scrollWidth > 1600;
  });
  if (bad) throw new Error(`${name}: the title does not fit`);
  await p.screenshot({ path: path.join(out, `${name}.jpg`), type: "jpeg", quality: 88 });
}
await b.close();
console.log(`art: ${Object.keys(pictures).length} pictures in ${out}`);
