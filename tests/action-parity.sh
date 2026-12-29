#!/usr/bin/env bash
# Every action in the registry (`actions --json`, for agents) is also listed in the web app
# (the Paperwork view reads web/src/paperwork/guides.json), with the same "agent" or "terminal".
set -euo pipefail
cd "$(dirname "$0")/.."
agent="$(bin/paperbeaver actions --json | jq -r '.[] | "\(.name) \(.runs)"' | sort)"
ui="$(jq -r '.actions[] | "\(.name) \(.runs)"' web/src/paperwork/guides.json | sort)"
[ -n "$agent" ] && [ "$agent" = "$ui" ] ||
  { echo "FAIL: agent and web action lists differ. Run scripts/export-guides.sh"; diff <(echo "$agent") <(echo "$ui"); exit 1; }
echo "ok: $(echo "$agent" | wc -l | tr -d ' ') actions on both paths"
