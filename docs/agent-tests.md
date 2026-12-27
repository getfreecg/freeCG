# Claude, Codex and Mistral Vibe with freeCG

Does an agent answer the same question with less when it has freeCG? That depends on the agent.

**This comparison is not finished.** Only Claude had the full test, with freeCG 1.0. Codex and Vibe had small trials. All of them will get the same questions with version 3.0, and this page will then have one table.

| Agent and model, low effort | freeCG | Questions × runs | Tokens | Time | Tool calls | In short |
| --- | --- | ---: | ---: | ---: | ---: | --- |
| Claude Code, Opus 5.6 | 1.0 | 7 × 4 | **-21%** | **-28%** | **-68%** | Saves, and costs 40% less |
| Mistral Vibe, Mistral 5 Flash | 2.2.0 | 4 × 3 | **-49%** | **-48%** | **-29%** | Saves, but needs a [rule](agents.md#how-the-agent-should-use-it) |
| Codex, GPT-6.2 Sol, on code it does not know | after 2.4.0 | 3 × 4 | **-21%** | -6% | **-22%** | Saves on two of three questions |
| Codex, GPT-6.2 Sol, on raft and scrapy | after 2.4.0 | 4 × 4 | +3% | +2% | -9% | No gain on projects it knows by heart |

Do not compare the rows with each other. The questions, the versions of freeCG and the number of runs differ. For Claude the changes are averaged per project, for the other two they come from the means below.

## Codex

Codex already knows well-known projects. Its first search in scrapy names functions that it has not read yet, so there is little left to save. The code of freeCG is newer than the model, which is closer to your own project. We asked three questions about it: how something works, where something is checked, and what a change needs. Mean per question, 12 runs in each row:

| Code that Codex does not know | Tokens | Tool calls | Seconds |
| --- | ---: | ---: | ---: |
| No freeCG | 110,004 | 5.3 | 25.9 |
| freeCG after 2.4.0 | **86,835** | **4.1** | 24.4 |

- Two changes made the difference. Codex is told how to call the tool without looking it up first, and an answer now has the parts of each file that fit the question best.
- freeCG 2.4.0 did not save tokens on the same questions: 114,316 against 112,633 without it (9 runs each).
- An earlier build of the same change gave -15% there and +8% on raft and scrapy (3 runs per question).
- It is one project, and the one that freeCG is made in. The test of version 3.0 uses other projects.

## Codex and Vibe, 2.2.0

Four questions about raft and scrapy: how something works, what a change needs, and where a bug is. Mean per question:

| | Runs | Tokens | Tool calls | Seconds | Expected parts named |
| --- | ---: | ---: | ---: | ---: | ---: |
| Mistral 5 Flash, no freeCG | 12 | 289,617 | 9.6 | 43.8 | 60% |
| Mistral 5 Flash, freeCG 2.1.0 | 12 | 272,271 | 12.4 | 38.3 | 56% |
| Mistral 5 Flash, freeCG 2.2.0 | 12 | **147,452** | **6.8** | **22.6** | **75%** |
| GPT-6.2 Sol, no freeCG | 8 | 88,091 | 4.9 | 27.8 | 55% |
| GPT-6.2 Sol, freeCG 2.2.0 | 8 | 81,142 | 2.8 | 26.6 | 60% |

- **Vibe** cuts tool answers over 4,000 tokens, so the model lost most of the code. Since 2.2.0 it gets shorter answers that arrive whole.
- **Codex Sol** used fewer tokens in all only because of one question. On the other three it used more, and tokens that were not cached rose by 56%.
- **Codex Astra** was tried once per question and used 63% more tokens with freeCG. One run is too few to rely on.
- freeCG was changed with the help of these four questions, so other questions can give worse results.

## Claude

Seven questions about seven projects that were not used for tuning, four runs each. The average question cost $0.24 instead of $0.40, and the answers named 87.5% of the expected parts with and without freeCG. [Every project, other tools and the limits](release-candidate.md#agent-benchmark).

## What this does not show

- **High effort** was not tested with any agent.
- **Expected parts** are names that a good answer should mention. They show whether an answer is complete, not whether each statement is right.
- Tokens are all text that the model reads and writes, including text it reads again from its cache.

The [script](../baseline/agent-bench/run.py) asks all three agents and hides your own rules and settings from them.
