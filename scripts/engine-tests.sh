#!/usr/bin/env bash
# The engine tests, for scripts/check.sh and the Mac job in ci.yml. Each slow random test runs
# in its own process with its own test home (named by the process id): every key read walks the
# test home, which the other tests fill (#74). These processes run side by side.
set -euo pipefail
cd "$(dirname "$0")/../engine"

# "<test file> <test name>", the slowest ones first
alone=(
  "citizenship_rows no_row_is_lost_and_no_block_stays_in_any_history"
  "citizenship no_order_of_collects_puts_and_restores_reads_more_days_than_the_truth"
  "citizenship_rows each_removed_row_is_named_until_a_put_and_nothing_else_is"
  "citizenship_rows every_lease_row_is_saved_or_named"
  "citizenship_rows every_linkedin_education_row_is_saved_or_named"
  "citizenship_rows every_linkedin_position_row_is_saved_or_named"
)
at_once=4

# cargo skips by name in every file, so each name above must belong to one test only.
for t in "${alone[@]}"; do
  [ "$({ grep -rhE "fn ${t#* }\(" src tests || true; } | wc -l)" -eq 1 ] ||
    { echo "engine-tests: the name '${t#* }' is not used exactly once" >&2; exit 1; }
done

skip=()
for t in "${alone[@]}"; do skip+=(--skip "${t#* }"); done
cargo test --quiet -- --exact "${skip[@]}"

logs="$(mktemp -d "${TMPDIR:-/tmp}/engine-tests.XXXXXX")"
pids=()
codes=()
shown=0
# A cancelled or timed-out job gets no summary: print the logs that are still unprinted.
print_logs() {
  for (( ; shown < ${#pids[@]}; shown++)); do
    echo "engine-tests: ${alone[shown]% *} ${alone[shown]#* }"
    cat "$logs/$shown"
  done
}
trap 'print_logs; rm -rf "$logs"' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
finish() {
  codes[$1]=0
  wait "${pids[$1]}" || codes[$1]=$?
}
n=${#alone[@]}
for ((i = 0; i < n; i++)); do
  if ((i >= at_once)); then finish $((i - at_once)); fi
  t="${alone[i]}"
  cargo test --quiet --test "${t% *}" -- --exact "${t#* }" >"$logs/$i" 2>&1 &
  pids[i]=$!
done
for ((i = n > at_once ? n - at_once : 0; i < n; i++)); do finish "$i"; done

bad=0
for ((i = 0; i < n; i++)); do
  t="${alone[i]}"
  echo "engine-tests: ${t% *} ${t#* }"
  cat "$logs/$i"
  shown=$((i + 1))
  if ((codes[i] != 0)); then
    echo "engine-tests: '${t#* }' in ${t% *} failed (exit ${codes[i]})" >&2
    bad=1
  # cargo passes when a name matches no test, so a renamed test must fail here.
  elif ! grep -q '^test result: ok\. 1 passed' "$logs/$i"; then
    echo "engine-tests: no test '${t#* }' in ${t% *}. Fix the list in scripts/engine-tests.sh" >&2
    bad=1
  fi
done
exit "$bad"
