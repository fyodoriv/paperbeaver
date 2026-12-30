# 7. The evals call a model

- **Status**: accepted
- **Date**: 2026-12-29

## Context

Nobody knew how often an agent follows the rules in the skills. Only a real model can show it
([issue 23](https://github.com/fyodoriv/paperbeaver/issues/23)).

## Decision

- **Only `evals/run.sh --model` calls a model.** The app, the page and the engine still call none. The
  gate calls none.
- **Local first**: Ollama on this computer. The `claude` CLI is an explicit choice (`haiku` or `sonnet`),
  because it is the agent that real users have.
- **Made-up data only**, in a temp folder. The model has no shell: only read verbs of `bin/paperbeaver`.
- **A small runner of our own** (Node, no new package). `promptfoo` and `inspect_ai` run repeated cases
  and grade them, but we would still write the sandboxed tools and the `claude` route ourselves, and each
  adds a large install to a project that has two small ones.

## Consequences

- With `claude`, the skill texts and the made-up data go to Anthropic. They are public or made up.
- A run takes from minutes to hours, so it is not part of the gate. Numbers age: each result names its
  date and commit.
