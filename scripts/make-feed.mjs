#!/usr/bin/env node
// The podcast feed of the official audio book: web/public/listen.xml, from web/src/exam/audio.json.
// It holds only links. Every file plays from canada.ca; nothing is copied.
//   node scripts/make-feed.mjs          write the feed
//   node scripts/make-feed.mjs --check  exit 1 when the feed is not up to date
//   node scripts/make-feed.mjs --live   also ask canada.ca if each file is there and has the same size
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = path.join(path.dirname(fileURLToPath(import.meta.url)), "..");
const OUT = path.join(ROOT, "web/public/listen.xml");
const { site, files, page, chapters } = JSON.parse(fs.readFileSync(path.join(ROOT, "web/src/exam/audio.json"), "utf8"));
const x = (s) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
const problems = [];
if (new Set(chapters.map((c) => c.file)).size !== chapters.length) problems.push("two chapters use one file");
for (const c of chapters)
  if (!c.title || !/^\d\d-[a-z-]+\.mp3$/.test(c.file) || !(c.bytes > 0) || !(c.seconds > 0))
    problems.push(`a chapter is not complete: ${JSON.stringify(c)}`);

// The files are dated Nov 8, 2017 on canada.ca. One minute apart keeps every app in book order.
const date = (i) => new Date(Date.UTC(2017, 10, 8, 12, i)).toUTCString();
const about =
  "The official study guide for the Canadian citizenship test, read aloud, one chapter per episode. The audio plays from canada.ca. It is from 2017 or earlier, so names of office holders are out of date. This feed is made by paperbeaver, not by the Government of Canada.";
const feed = `<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0" xmlns:itunes="http://www.itunes.com/dtds/podcast-1.0.dtd" xmlns:atom="http://www.w3.org/2005/Atom">
  <channel>
    <title>Discover Canada: the citizenship test book</title>
    <link>${site}</link>
    <atom:link href="${site}listen.xml" rel="self" type="application/rss+xml"/>
    <language>en-ca</language>
    <description>${x(about)}</description>
    <copyright>Audio: Immigration, Refugees and Citizenship Canada</copyright>
    <itunes:author>Audio by Immigration, Refugees and Citizenship Canada</itunes:author>
    <itunes:image href="${site}icon-maskable.png"/>
    <itunes:category text="Education"/>
    <itunes:explicit>false</itunes:explicit>
    <itunes:type>serial</itunes:type>
    <itunes:block>Yes</itunes:block>
${chapters
  .map(
    (c, i) => `    <item>
      <title>${x(c.title)}</title>
      <itunes:episode>${i + 1}</itunes:episode>
      <itunes:episodeType>full</itunes:episodeType>
      <itunes:duration>${c.seconds}</itunes:duration>
      <guid isPermaLink="false">discover-canada-${c.file.slice(0, 2)}</guid>
      <pubDate>${date(i)}</pubDate>
      <link>${page}</link>
      <description>${x(`Chapter ${i + 1} of ${chapters.length}. Official page: ${page}`)}</description>
      <enclosure url="${files}${c.file}" length="${c.bytes}" type="audio/mpeg"/>
    </item>`,
  )
  .join("\n")}
  </channel>
</rss>
`;
if (process.argv.includes("--check")) {
  if (!fs.existsSync(OUT) || fs.readFileSync(OUT, "utf8") !== feed)
    problems.push("web/public/listen.xml is out of date. Run node scripts/make-feed.mjs");
} else if (!problems.length) fs.writeFileSync(OUT, feed);
if (process.argv.includes("--live"))
  for (const c of chapters) {
    const r = await fetch(files + c.file, { method: "HEAD", signal: AbortSignal.timeout(30_000) }).catch((e) => e);
    const size = Number(r.headers?.get("content-length"));
    if (!r.ok) problems.push(`${c.file}: ${r.status ?? r.message}`);
    else if (size !== c.bytes) problems.push(`${c.file}: ${size} bytes, expected ${c.bytes}`);
    else if (r.headers.get("accept-ranges") !== "bytes") problems.push(`${c.file}: podcast apps cannot skip in it`);
  }
for (const m of problems) console.log(`✗ ${m}`);
console.log(`audio: ${chapters.length} chapters, ${problems.length} problem(s)`);
process.exit(problems.length ? 1 : 0);
