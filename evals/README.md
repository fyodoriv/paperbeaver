# Evals

Cases that pin how an agent behaves with the skills. Synthetic data only.

- `cases/`: one YAML file per skill. Each case has `input`, `should` (`act` or `refrain`) and `expect`.
- `rubric.md`: pass/fail criteria.
- `run.sh`: checks the case files (fields, skill exists). **It does not run a model.**

To grade behavior, give an agent each case's `input` with a scratch data folder
(`PAPERBEAVER_PRIVATE` in the temp folder) and judge the answer against `expect` and the rubric.
