#!/usr/bin/env bash
# Checks the eval case files. It calls no model: paperbeaver has none (config/models.yaml).
set -euo pipefail
cd "$(dirname "$0")/.."
fail=0
for f in evals/cases/*.yaml; do
  skill="$(sed -n 's/^skill: //p' "$f" | sort -u)"
  [ -f "skills/$skill/SKILL.md" ] || { echo "FAIL $f: no skill '$skill'"; fail=1; }
  cases="$(grep -c '^id: ' "$f" || true)"
  for key in suite skill should input expect; do
    [ "$(grep -c "^$key:" "$f" || true)" = "$cases" ] || { echo "FAIL $f: each case needs '$key'"; fail=1; }
  done
done
for s in skills/*/; do
  name="$(basename "$s")"
  grep -qx "skill: $name" evals/cases/*.yaml || { echo "FAIL: skill $name has no case"; fail=1; }
done
[ "$fail" = 0 ] && echo "evals: case files are complete (behavior is graded by hand)"
exit "$fail"
