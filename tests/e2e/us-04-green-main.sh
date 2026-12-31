#!/usr/bin/env bash
# US-04 (error): only a push run of this repository's own main may be the "last green main".
# A fork can have a green pull request run from a branch that it calls main.
# The filter that CI uses runs on saved answers of the GitHub API, and so does the script that finds
# the pull request whose green gate may vouch for a refused row.
set -euo pipefail
source "$(dirname "$0")/lib.sh"
FILTER="$ROOT/scripts/last-green-main.jq"
CI="$ROOT/.github/workflows/ci.yml"

run_of() { printf '{"head_sha":"%s","head_branch":"%s","event":"%s","head_repository":{"full_name":"%s"}}' "$@"; }
pick() { OUT="$(printf '{"workflow_runs":[%s]}' "$(IFS=,; echo "$*")" | jq -r --arg repo owner/app -f "$FILTER")"; }
FORK="$(run_of fork111 main pull_request stranger/app)"
FORK_PUSH="$(run_of fork222 main push stranger/app)"
OWN_PR="$(run_of pr333 main pull_request owner/app)"
OTHER="$(run_of other444 feature push owner/app)"
GOOD="$(run_of good555 main push owner/app)"
GONE='{"head_sha":"gone666","head_branch":"main","event":"push","head_repository":null}'

pick "$FORK" "$FORK_PUSH" "$OWN_PR" "$OTHER" "$GONE" "$GOOD"
[ "$OUT" = good555 ] || fail "not the push run of our own main: $OUT"
pick "$FORK"; [ -z "$OUT" ] || fail "a fork's run is taken: $OUT"
# An error answer of the API names no commit.
OUT="$(echo '{"message":"Not Found"}' | jq -r --arg repo owner/app -f "$FILTER")"
[ -z "$OUT" ] || fail "an error answer is taken: $OUT"

# CI asks for push runs of main only, and reads the answer with this filter.
OUT="$(cat "$CI")"
has 'runs?branch=main&event=push&status=success&per_page=20' 'scripts/last-green-main.jq'

# On a push to main, the pull request of the pushed commit may vouch for a refused row: only when
# the newest "gate" check of GitHub Actions on its last commit passed. A stand-in for gh answers.
mkdir -p "$E2E_TMP/tools"
cat > "$E2E_TMP/tools/gh" <<'SH'
#!/bin/sh
# gh api <address>: prints the saved answer for it. No saved answer: fails, as gh does.
case "$2" in
  repos/owner/app/commits/*/pulls) cat "$ANSWERS/pulls.json" ;;
  "repos/owner/app/commits/$HEAD_SHA/check-runs?check_name=gate&filter=all&per_page=100") cat "$ANSWERS/checks.json" ;;
  *) echo "gh: not found" >&2; exit 1 ;;
esac
SH
chmod +x "$E2E_TMP/tools/gh"
export ANSWERS="$E2E_TMP" HEAD_SHA=1111111111111111111111111111111111111111
MERGED=2222222222222222222222222222222222222222
# pull [jq]: the merged pull request of $MERGED, changed by the filter.
pull() {
  jq -n --arg head "$HEAD_SHA" --arg merged "$MERGED" '[{ merged_at: "2028-03-01T00:00:00Z",
    merge_commit_sha: $merged, head: { sha: $head }, base: { ref: "main", repo: { full_name: "owner/app" } } }]' |
    jq "${1:-.}" > "$E2E_TMP/pulls.json"
}
# gate ID:CONCLUSION[:APP]...: the check runs named "gate" on the head.
gate() {
  local r id conclusion app list=()
  for r in "$@"; do
    IFS=: read -r id conclusion app <<<"$r"
    list+=("$(jq -n --argjson id "$id" --arg c "$conclusion" --arg app "${app:-github-actions}" \
      '{ id: $id, name: "gate", app: { slug: $app },
         status: (if $c == "" then "in_progress" else "completed" end), conclusion: (if $c == "" then null else $c end) }')")
  done
  printf '%s\n' "${list[@]:-}" | jq -s '{ total_count: length, check_runs: . }' > "$E2E_TMP/checks.json"
}
proven() {
  CODE=0
  # BASH_ENV off: a profile there could put the real gh first again.
  OUT="$(env -u BASH_ENV PATH="$E2E_TMP/tools:$PATH" bash "$ROOT/scripts/proven-head.sh" owner/app "$MERGED" 2>/dev/null)" || CODE=$?
}
proof() { proven; [ "$CODE" -eq 0 ] && [ "$OUT" = "$HEAD_SHA" ] || fail "no proof ($CODE): $*"; }
none() { proven; [ "$CODE" -ne 0 ] && [ -z "$OUT" ] || fail "proof ($CODE): $*"; }

pull; gate 7:success; proof "a passed gate"
gate 7:failure 9:success; proof "the newest run passed"
gate 9:success 7:failure; proof "the newest run passed, listed first"
gate 7:success 9:failure; none "the newest run failed"
gate 9:failure 7:success; none "the newest run failed, listed first"
gate 7:success 9:; none "the newest run has not ended"
for c in failure cancelled skipped neutral; do gate "7:$c"; none "gate $c"; done
gate; none "no gate run"
gate 7:success:other-app; none "only another app's check"
gate 7:failure 9:success:other-app; none "another app's newer check"
gate 7:success; jq '.total_count = 101' "$E2E_TMP/checks.json" > "$E2E_TMP/more.json"
cp "$E2E_TMP/more.json" "$E2E_TMP/checks.json"; none "not every run was listed"
echo '{"message":"Not Found"}' > "$E2E_TMP/checks.json"; none "an error answer for the checks"
rm "$E2E_TMP/checks.json"; none "the checks cannot be read"
gate 7:success
pull '.[0].merged_at = null'; none "not merged"
pull '.[0].merge_commit_sha = "3"'; none "another commit came from it"
pull '.[0].base.ref = "other"'; none "merged into another branch"
pull '.[0].base.repo.full_name = "stranger/app"'; none "another repository"
pull '.[0].head.sha = "main"'; none "the head is not a commit id"
pull '[]'; none "no pull request"
pull '. + .'; none "two pull requests for one commit"
echo '{"message":"Not Found"}' > "$E2E_TMP/pulls.json"; none "an error answer for the pull request"
rm "$E2E_TMP/pulls.json"; none "the pull request cannot be read"

# CI looks for the proof only on a push to main, and fetches that commit.
OUT="$(cat "$CI")"
has "if: github.event_name == 'push' && github.ref == 'refs/heads/main'" \
  'scripts/proven-head.sh "$REPO" "$GITHUB_SHA"' 'git fetch --quiet --no-tags origin "$head"' \
  'echo "CHECK_PROVEN=$head" >> "$GITHUB_ENV"'

# The job that reads pull requests and checks has these rights and no other.
OUT="$(awk '/^  [a-z]/ { job = $1 } job == "linux:" && /^    [a-z]/ { key = $1 }
  job == "linux:" && key == "permissions:" && /^      / { print $1, $2 }' "$CI")"
[ "$OUT" = $'contents: read\nactions: read\npull-requests: read\nchecks: read' ] || fail "the linux job's rights: $OUT"

# The step's own script, run as GitHub runs it (bash -e): a failed lookup or a failed fetch gives no
# proof, so the run stops as it did before, and the step itself does not fail.
awk '/name: Which pull request head has a green gate/ { step = 1 }
  step && /^        run: \|/ { body = 1; next }
  body && !/^          / { exit }
  body { sub(/^          /, ""); print }' "$CI" > "$E2E_TMP/step.sh"
mkdir -p "$E2E_TMP/job/scripts" "$E2E_TMP/job/tools"
printf '#!/bin/sh\n[ "$LOOKUP" = ok ] && echo "$HEAD_SHA"\n' > "$E2E_TMP/job/scripts/proven-head.sh"
printf '#!/bin/sh\n[ "$FETCH" = ok ]\n' > "$E2E_TMP/job/tools/git"
chmod +x "$E2E_TMP/job/scripts/proven-head.sh" "$E2E_TMP/job/tools/git"
# step LOOKUP FETCH WANTED: the step ends well and leaves CHECK_PROVEN=WANTED.
step() {
  : > "$E2E_TMP/env"
  CODE=0
  OUT="$(cd "$E2E_TMP/job" && env -u BASH_ENV PATH="$E2E_TMP/job/tools:$PATH" LOOKUP="$1" FETCH="$2" \
    REPO=owner/app GITHUB_SHA="$MERGED" GITHUB_ENV="$E2E_TMP/env" bash -e "$E2E_TMP/step.sh" 2>&1)" || CODE=$?
  [ "$CODE" -eq 0 ] && [ "$(cat "$E2E_TMP/env")" = "CHECK_PROVEN=$3" ] ||
    fail "lookup $1, fetch $2: exit $CODE, $(cat "$E2E_TMP/env") $OUT"
}
step ok ok "$HEAD_SHA"
step fail ok ""
step ok fail ""
echo "ok US-04 green main"
