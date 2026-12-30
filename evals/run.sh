#!/usr/bin/env bash
# Evals. With no option it calls no model: it checks the cases and tests the grader.
#   evals/run.sh                          the gate check
#   evals/run.sh --model ollama:qwen3:14b run a model (or claude:haiku). See evals/README.md.
set -euo pipefail
cd "$(dirname "$0")/.."
exec node evals/lib/run.mjs "$@"
