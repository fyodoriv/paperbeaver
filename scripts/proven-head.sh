#!/usr/bin/env bash
# The last commit of the merged pull request that made a commit of main, when the newest `gate`
# check of GitHub Actions on that commit passed. In every other case it prints nothing and fails.
# .github/workflows/ci.yml runs it on a push to main (docs/decisions/0004).
#   scripts/proven-head.sh <owner/repo> <commit>
set -euo pipefail
repo="$1" commit="$2"
pulls="$(gh api "repos/$repo/commits/$commit/pulls")"
head="$(jq -r --arg repo "$repo" --arg commit "$commit" '
  [.[] | select(.merged_at != null and .merge_commit_sha == $commit and .base.ref == "main"
    and .base.repo.full_name == $repo)]
  | if length == 1 then .[0].head.sha else "" end' <<<"$pulls")"
[[ "$head" =~ ^[0-9a-f]{40}$ ]]
# Every gate run must be in the answer: a later one that failed must not be missed.
runs="$(gh api "repos/$repo/commits/$head/check-runs?check_name=gate&filter=all&per_page=100")"
jq -e '.total_count == (.check_runs | length) and
  ([.check_runs[] | select(.name == "gate" and .app.slug == "github-actions")] | max_by(.id)
   | .status == "completed" and .conclusion == "success")' >/dev/null <<<"$runs"
printf '%s\n' "$head"
