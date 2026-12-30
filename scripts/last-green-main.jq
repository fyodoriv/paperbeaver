# The newest run that may be the base of the checks: a push to main of this repository ($repo).
# Read by .github/workflows/ci.yml from the answer of the GitHub API, which also lists a fork's
# pull request runs when the fork's branch is called main.
[.workflow_runs[]? | select(.event == "push" and .head_branch == "main" and .head_repository.full_name == $repo)]
| first | .head_sha // ""
