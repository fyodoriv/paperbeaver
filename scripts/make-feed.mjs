#!/usr/bin/env node
// The podcast feed of the official audio book: web/public/listen.xml, from web/src/exam/audio.json.
// It holds only links. Every file plays from canada.ca; nothing is copied.
//   node scripts/make-feed.mjs          write the feed
//   node scripts/make-feed.mjs --check  exit 1 when the feed is not up to date
//   node scripts/make-feed.mjs --live   also ask canada.ca if each file is there and has the same size
// A website that refuses or does not answer is NOT CHECKED (scripts/download.mjs). That is a warning.
// It fails with exit 3 when a chapter there is new or changed against the base, when no site
// answered, and in the weekly run.
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { askOthers, base, download, net, notChecked, weekly } from "./download.mjs";

const ROOT = path.join(path.dirname(fileURLToPath(import.meta.url)), "..");
const OUT = path.join(ROOT, "web/public/listen.xml");
const AUDIO = "web/src/exam/audio.json";
const { site, files, page, read, chapters } = JSON.parse(fs.readFileSync(path.join(ROOT, AUDIO), "utf8"));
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
const stop = [];
let undone = 0; // addresses the live check could not read
if (process.argv.includes("--live")) await live();
for (const m of problems) console.log(`✗ ${m}`);
const skipped = process.argv.includes("--live") ? `, ${undone} check(s) not done` : "";
console.log(`audio: ${chapters.length} chapters, ${problems.length} problem(s)${skipped}`);
process.exit(problems.length ? 1 : stop.length ? 3 : 0);

/** Each address is asked once; a refused one is printed once. */
async function ask(url, method, take, asked) {
  const key = `${method} ${url}`;
  if (!asked.has(key)) {
    const got = await download(url, { method }, take);
    if (got.down) {
      undone++;
      notChecked("check-audio", url, got.down);
    }
    asked.set(key, got);
  }
  return asked.get(key);
}

/** What a website must show for a chapter: a change here needs a look at the website. */
function claims(audio) {
  return new Map(audio.chapters.map((c) => [c.file, JSON.stringify([audio.read, audio.files, c.read, c.bytes, c.now])]));
}

async function live() {
  const asked = new Map();
  const unread = [];
  for (const c of chapters) {
    const refused = [];
    const see = async (url, method = "GET", take = (r) => r.text()) => {
      const got = await ask(url, method, take, asked);
      if (got.down) refused.push(url);
      return got;
    };
    const chapter = await see(`${read}${c.read}.html`);
    if (chapter.dead) problems.push(`${c.read}: the page is not there (${chapter.dead})`);
    else if (!chapter.down && !chapter.value.includes(c.file)) problems.push(`${c.read}: the page does not link ${c.file}`);
    if (c.now) {
      const source = await see(c.now.source);
      if (source.dead) problems.push(`${c.title}: its source is not there: ${c.now.source} (${source.dead})`);
    }
    const file = await see(files + c.file, "HEAD", (r) => r.headers);
    if (file.dead) problems.push(`${c.file}: ${file.dead}`);
    else if (!file.down) {
      const size = Number(file.value.get("content-length"));
      if (size !== c.bytes) problems.push(`${c.file}: ${size} bytes, expected ${c.bytes}`);
      else if (file.value.get("accept-ranges") !== "bytes") problems.push(`${c.file}: podcast apps cannot skip in it`);
    }
    if (refused.length) unread.push({ c, url: refused[0] });
  }
  if (!unread.length) return;
  try {
    const { ref, git } = base();
    const before = claims(JSON.parse(git("show", `${ref}:${AUDIO}`)));
    const now = claims({ read, files, chapters });
    for (const { c, url } of unread)
      if (before.get(c.file) !== now.get(c.file)) stop.push(`${c.file} is new or changed, and a page was not read: ${url}`);
  } catch {
    stop.push("cannot read the base, so a new or changed chapter could be among those not checked");
  }
  if (net.asked && !net.answered) await askOthers(chapters.flatMap((c) => [c.now?.source, files + c.file].filter(Boolean)));
  if (net.asked && !net.answered) stop.push("no site answered: is the network up?");
  if (weekly()) stop.push("the weekly run needs every page");
  for (const h of stop) console.log(`STOP: ${h}`);
}
