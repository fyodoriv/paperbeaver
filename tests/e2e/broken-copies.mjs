// Named broken copies (mutation testing): one deliberate mistake each, which a test must catch.
//   node tests/e2e/broken-copies.mjs <name> <repo root of a copy>
// It fails when the text to break is no longer there, so a rewrite cannot hollow out a test.
import fs from "node:fs";
import path from "node:path";

const GUIDE = "scripts/check-guide.mjs";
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
