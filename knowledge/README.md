# Knowledge

The facts live next to the code, so checks can test them. Nothing is copied here.

| File | Topic | Source |
|---|---|---|
| `web/src/exam/questions/*.json` | practice questions with guide quotes | [Discover Canada](https://www.canada.ca/en/immigration-refugees-citizenship/corporate/publications-manuals/discover-canada/read-online.html); office holders: each question's `source` |
| `web/src/exam/audio.json` | chapters, sizes and lengths of the audio book | [Discover Canada audio](https://www.canada.ca/en/immigration-refugees-citizenship/corporate/publications-manuals/discover-canada/discover-canada-audio.html) |
| `engine/processes/*.json` | passport, after citizenship, PR card renewal | official pages, cited per item |
| `engine/src/paperwork/facts.rs` | citizenship application | official IRCC pages, cited per item |
| `web/src/exam/TestDay.tsx` | test day | [IRCC test pages](https://www.canada.ca/en/immigration-refugees-citizenship/services/canadian-citizenship/test/study.html) |

The guide text is not in git. `scripts/check-guide.mjs` fetches it into `.cache/guide`.
