#!/usr/bin/env bash
# Writes the public checklists the web app shows, from the engine (the one source).
#   scripts/export-guides.sh          write web/src/paperwork/guides.json
#   scripts/export-guides.sh --check  exit 1 when the file is out of date
set -euo pipefail
cd "$(dirname "$0")/.."
file=web/src/paperwork/guides.json
new="$(bin/paperbeaver guides | jq '[.[] | {id, title, summary, steps: [.steps[] | {id, title, items: [.items[] | {id, title, how, owner_only, when: (.when // null), sources: [.sources[] | {url, title, checked}] | unique_by(.url)}]}]}]')"
actions="$(bin/paperbeaver actions --json)"
both="$(jq -n --argjson g "$new" --argjson a "$actions" '{guides: $g, actions: $a}')"
if [ "${1:-}" = --check ]; then
  [ "$both" = "$(cat "$file")" ] || { echo "$file is out of date. Run: scripts/export-guides.sh" >&2; exit 1; }
  echo "ok: the web app shows the engine's checklists and actions"
else
  printf '%s\n' "$both" > "$file"
  echo "wrote $file"
fi
