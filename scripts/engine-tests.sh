#!/usr/bin/env bash
# The engine tests, for scripts/check.sh and the Mac job in ci.yml. Each slow random test runs
# alone in its own process: every key read walks the test home, which the other tests fill (#74).
set -euo pipefail
cd "$(dirname "$0")/../engine"

# "<test file> <test name>"
alone=(
  "citizenship no_order_of_collects_puts_and_restores_reads_more_days_than_the_truth"
  "citizenship_rows every_lease_row_is_saved_or_named"
  "citizenship_rows every_linkedin_education_row_is_saved_or_named"
  "citizenship_rows every_linkedin_position_row_is_saved_or_named"
  "citizenship_rows no_row_is_lost_and_no_block_stays_in_any_history"
)

# cargo skips by name in every file, so each name above must belong to one test only.
for t in "${alone[@]}"; do
  [ "$({ grep -rhE "fn ${t#* }\(" src tests || true; } | wc -l)" -eq 1 ] ||
    { echo "engine-tests: the name '${t#* }' is not used exactly once" >&2; exit 1; }
done

skip=()
for t in "${alone[@]}"; do skip+=(--skip "${t#* }"); done
cargo test --quiet -- --exact "${skip[@]}"

for t in "${alone[@]}"; do
  out="$(cargo test --quiet --test "${t% *}" -- --exact "${t#* }" 2>&1)" || { echo "$out"; exit 1; }
  echo "$out"
  # cargo passes when a name matches no test, so a renamed test must fail here.
  grep -q '^test result: ok\. 1 passed' <<<"$out" ||
    { echo "engine-tests: no test '${t#* }' in ${t% *}. Fix the list in scripts/engine-tests.sh" >&2; exit 1; }
done
