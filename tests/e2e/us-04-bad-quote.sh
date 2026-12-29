#!/usr/bin/env bash
# US-04 (error): a quote that is not in the guide is reported, so a made-up fact cannot pass.
set -euo pipefail
source "$(dirname "$0")/lib.sh"
cd "$ROOT"
OUT="$(node --input-type=module -e '
import { problems } from "./scripts/check-guide.mjs";
const q = { id: "made-up", q: "Which answer is made up?", answers: ["a1", "b2", "c3", "d4"],
  why: "A synthetic question for the test.", level: 1, chapter: "canadas-history",
  quote: "This sentence is not in the guide at all." };
console.log(problems("history", [q], { "canadas-history": "the real guide text" }).join("\n"));
')"
has "history/made-up: quote not in canadas-history"
echo "ok US-04 bad quote"
