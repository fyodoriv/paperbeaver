// Named broken copies (mutation testing): one deliberate mistake each, which a test must catch.
//   node tests/e2e/broken-copies.mjs <name> <repo root of a copy>
// It fails when the text to break is no longer there, so a rewrite cannot hollow out a test.
import fs from "node:fs";
import path from "node:path";

const GUIDE = "scripts/check-guide.mjs";
const AUDIO = "scripts/make-feed.mjs";
/** name: [file, the good text, the broken text] */
export const COPIES = {
  "claim-without-quote": [GUIDE, "[q.quote, q.proof,", "[q.proof,"],
  "claim-without-source": [GUIDE, "q.proof, q.source,", "q.proof,"],
  "claim-without-now": [GUIDE, "q.checked, q.now,", "q.checked,"],
  "now-page-not-looked-at": [GUIDE, "q.source, q.now?.source];", "q.source];"],
  "second-source-not-looked-at": [GUIDE, "q.also?.source, q.source,", "q.source,"],
  "limit-200": [GUIDE, "const MAX_UNREAD = 20;", "const MAX_UNREAD = 200;"],
  "event-before-ignored": ["scripts/download.mjs", "?? event.before ", ""],
  "merge-group-ignored": ["scripts/download.mjs", "?? event.merge_group?.base_sha ", ""],
  "green-main-ignored": ["scripts/download.mjs", "process.env.CHECK_BASE || ", ""],
  "no-time-limit": [GUIDE, "}, LIMIT_MS).unref();", "}, 1e9).unref();"],
  "claim-without-chapter": [GUIDE, "q.source, q.chapter,", "q.source,"],
  "second-page-need-not-name": [GUIDE, "[q, q.also].filter(Boolean))", "[q])"],
  "other-office-counts": [GUIDE, "(?<!(?:deputy|former|vice)[ -])", ""],
  "longer-name-counts": [GUIDE, "return !before || ", "return true || "],
  "left-holder-not-looked-at": [GUIDE, "!party && pages[fact.source] ? gone(", "false ? gone("],
  "left-second-page-not-looked-at": [GUIDE, "!party && pages[fact.source] ? gone(", "!party && fact === q && pages[fact.source] ? gone("],
  "lone-row-no-warning": [GUIDE, "warn(`NOT CHECKED: ${topic}/${q.id}: no second", "console.log(`NOT CHECKED: ${topic}/${q.id}: no second"],
  "quoted-words-not-masked": [GUIDE, "`\"${mask(words).slice(0, 200)}\"", "`\"${words.slice(0, 200)}\""],
  "this-year-not-over": [GUIDE, "<= Number(today.slice(0, 4))", "< Number(today.slice(0, 4))"],
  "library-list-not-late": [GUIDE, "\n  \"https://www.legassembly.sk.ca/library/research-help/premiers-of-canada-and-leaders-of-opposition/\":\n    \"the Saskatchewan legislative library's list\",", ""],
  "audio-claim-without-now": [AUDIO, "c.bytes, c.now]", "c.bytes]"],
  "audio-claim-without-read": [AUDIO, "c.read, c.bytes,", "c.bytes,"],
  "audio-claim-without-addresses": [AUDIO, "[audio.read, audio.files, c.read,", "[c.read,"],
  "audio-no-base-passes": [AUDIO, 'stop.push("cannot read the base', 'String("cannot read the base'],
  "audio-size-not-compared": [AUDIO, "if (size !== c.bytes) problems.push(", "if (size !== c.bytes) String("],
  "audio-link-not-checked": [AUDIO, "!chapter.value.includes(c.file)", "false"],
  "audio-dead-page-passes": [AUDIO, "if (chapter.dead) problems.push(", "if (chapter.dead) String("],
  "audio-ranges-not-checked": [AUDIO, 'file.value.get("accept-ranges") !== "bytes"', "false"],
  "two-practice-counts": [
    "web/src/count.ts",
    '(mode: "practice" | "mock") => send(mode);',
    '(mode: "practice" | "mock") => (send(mode), mode === "practice" && send(mode));',
  ],
  "no-keepalive": ["web/src/count.ts", "    keepalive: true,\n", ""],
};

const [name, root] = process.argv.slice(2);
if (name) {
  const [file, good, bad] = COPIES[name] ?? [];
  const at = file && path.join(root, file);
  const text = at && fs.readFileSync(at, "utf8");
  if (!text?.includes(good)) {
    console.error(`broken-copies: nothing to break for ${name}`);
    process.exit(1);
  }
  fs.writeFileSync(at, text.replace(good, () => bad));
}
