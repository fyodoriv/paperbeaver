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
const { site, files, page, read, chapters } = JSON.parse(fs.readFileSync(path.join(ROOT, "web/src/exam/audio.json"), "utf8"));
const x = (s) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
const problems = [];
if (new Set(chapters.map((c) => c.file)).size !== chapters.length) problems.push("two chapters use one file");
for (const c of chapters)
  if (!c.title || !c.reader || !c.about || !c.read || (c.now && !(c.now.text && /^https:/.test(c.now.source))) || !/^\d\d-[a-z-]+\.mp3$/.test(c.file) || !(c.bytes > 0) || !(c.seconds > 0))
    problems.push(`a chapter is not complete: ${JSON.stringify(c)}`);

// The files are dated Nov 8, 2017 on canada.ca. One minute apart keeps every app in book order.
const date = (i) => new Date(Date.UTC(2017, 10, 8, 12, i)).toUTCString();
const maker = "This feed is made by paperbeaver, a free practice app. It is not from the Government of Canada.";
const old = "The recordings are from 2017 or earlier, so some names and rules are out of date.";
const a = (href, text) => `<a href="${href}">${x(text)}</a>`;
/** Show notes, twice: plain text for every app, and HTML with links for apps that show it. */
const about = `The official study guide for the Canadian citizenship test, read aloud, one chapter per episode. ${old} Practice for free, with today's facts: ${site} ${maker}`;
const aboutHtml = [
  "<p>The official study guide for the Canadian citizenship test, read aloud, one chapter per episode.</p>",
  `<p>${old}</p>`,
  `<ul><li>${a(site, "Practice questions and mock tests, free")}</li><li>${a(page, "The official audio page")}</li><li>${a(read.replace(/\/$/, ".html"), "Read the guide online")}</li></ul>`,
  `<p>${maker}</p>`,
].join("");
const notes = (c) => `${c.about}${c.now ? ` Newer than the recording: ${c.now.text}` : ""} Read by ${c.reader}.`;
const notesHtml = (c) =>
  [
    `<p>${x(c.about)}</p>`,
    c.now ? `<p><b>Newer than the recording:</b> ${x(c.now.text)} ${a(c.now.source, "Source")}</p>` : "",
    `<ul><li>${a(`${read}${c.read}.html`, "Read this chapter on canada.ca")}</li><li>${a(`${site}#practice`, "Practice questions and mock tests, free")}</li></ul>`,
    `<p>Read by ${x(c.reader)}. Audio: Immigration, Refugees and Citizenship Canada.</p>`,
  ].join("");
/** web/art/make-art.mjs draws the pictures when the website is built; none is in git. */
const feed = `<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0" xmlns:itunes="http://www.itunes.com/dtds/podcast-1.0.dtd" xmlns:atom="http://www.w3.org/2005/Atom" xmlns:content="http://purl.org/rss/1.0/modules/content/">
  <channel>
    <title>Discover Canada: Citizenship Test Audio Book</title>
    <link>${site}</link>
    <atom:link href="${site}listen.xml" rel="self" type="application/rss+xml"/>
    <language>en-ca</language>
    <description>${x(about)}</description>
    <content:encoded><![CDATA[${aboutHtml}]]></content:encoded>
    <copyright>Audio: Immigration, Refugees and Citizenship Canada</copyright>
    <itunes:author>Audio: Immigration, Refugees and Citizenship Canada. Feed: paperbeaver</itunes:author>
    <itunes:image href="${site}art/cover.jpg"/>
    <image><url>${site}art/cover.jpg</url><title>Discover Canada: Citizenship Test Audio Book</title><link>${site}</link></image>
    <itunes:category text="Education"><itunes:category text="Courses"/></itunes:category>
    <itunes:explicit>false</itunes:explicit>
    <itunes:type>serial</itunes:type>
    <itunes:block>Yes</itunes:block>
${chapters
  .map(
    (c, i) => `    <item>
      <title>${x(c.title)}</title>
      <itunes:title>${x(c.title)}</itunes:title>
      <itunes:episode>${i + 1}</itunes:episode>
      <itunes:episodeType>full</itunes:episodeType>
      <itunes:duration>${c.seconds}</itunes:duration>
      <itunes:image href="${site}art/${c.file.slice(0, 2)}.jpg"/>
      <guid isPermaLink="false">discover-canada-${c.file.slice(0, 2)}</guid>
      <pubDate>${date(i)}</pubDate>
      <link>${read}${c.read}.html</link>
      <description>${x(notes(c))}</description>
      <content:encoded><![CDATA[${notesHtml(c)}]]></content:encoded>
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
    const text = await fetch(`${read}${c.read}.html`, { signal: AbortSignal.timeout(30_000) })
      .then((r) => (r.ok ? r.text() : ""))
      .catch(() => "");
    if (!text) problems.push(`${c.read}: the page is not there`);
    else if (!text.includes(c.file)) problems.push(`${c.read}: the page does not link ${c.file}`);
    if (c.now && !(await fetch(c.now.source, { signal: AbortSignal.timeout(30_000) }).catch(() => ({}))).ok)
      problems.push(`${c.title}: its source is not there: ${c.now.source}`);
    const r = await fetch(files + c.file, { method: "HEAD", signal: AbortSignal.timeout(30_000) }).catch((e) => e);
    const size = Number(r.headers?.get("content-length"));
    if (!r.ok) problems.push(`${c.file}: ${r.status ?? r.message}`);
    else if (size !== c.bytes) problems.push(`${c.file}: ${size} bytes, expected ${c.bytes}`);
    else if (r.headers.get("accept-ranges") !== "bytes") problems.push(`${c.file}: podcast apps cannot skip in it`);
  }
for (const m of problems) console.log(`✗ ${m}`);
console.log(`audio: ${chapters.length} chapters, ${problems.length} problem(s)`);
process.exit(problems.length ? 1 : 0);
