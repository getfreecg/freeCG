# Claude, Codex and Mistral Vibe with freeCG

Is an answer cheaper with freeCG, and as correct? We asked three agents with four models, each with its own search and read tools, without freeCG and with it.

| Change in cost with freeCG, low effort | Code newer than the model | Every caller of a function | Famous projects |
| --- | ---: | ---: | ---: |
| Claude Code, Opus 5.6 | **-41%** | **-36%** | **-30%** |
| Mistral Vibe, Mistral 5 Flash | **-57%** | **-36%** | **-33%** |
| Codex, GPT-6.2 Sol | **-7%** | **-36%** | +2% |
| Codex, GPT-6.3 Astra | +30% | **-14%** | +19% |

Claude Code reports its cost. For Codex and Vibe a [script](../baseline/agent-bench/price.py) works it out from their tokens and the list prices of 27 December 2026. The answers were about as complete with freeCG as without. Your own code is closer to the first two columns, because no model has seen it.

## Is it worth it for you?

- **Claude Code: yes, on any code.** It was cheaper on all nine questions, by 14 to 67%.
- **Mistral Vibe: yes, with [our line in its instructions](agents.md#mistral-vibe).** It was cheaper on nine of ten questions, by 13 to 74%. Without the line it hardly uses freeCG, and with our earlier, shorter line it used 40% more tokens on famous projects.
- **Codex with Sol: for finding callers.** For questions about how code works it costs about the same with freeCG: less on eight of ten questions, but 30 and 34% more on Gin and Tokio.
- **Codex with Astra: only for finding callers.** It paid more on all ten questions about how code works, by 4 to 50%.
- **Better for Codex from 3.0.1 on.** It now gets shorter answers. On eight other questions, two runs each, Sol cost 9% less than without freeCG and Astra 10% less. With 3.0.0 they cost 3 and 6% more there. The tables below are still from 3.0.0. [Details](history.md#codex-and-mistral-vibe).
- **For small lookups you need no tool.** If the agent knows the file, reading it is cheapest.

**Why do they differ?** Without freeCG, Claude and Mistral search in many small steps, about 10 and 13 per question, and pay for the whole conversation again at each one. One answer of freeCG replaces most of them. Codex already packs its search into 2 to 5 larger steps, so there is less to save. It also reads old text again at a twentieth of the price of new text, and an answer of freeCG is new text.

**Corrected on 27 December 2026.** This page first compared Codex and Vibe by all their tokens, as if text from the cache cost as much as new text. Codex looked better that way than it is: Sol 6 to 25% cheaper, and Astra 6 and 15% cheaper on two of three kinds of questions. The runs are the same. The tokens are still in the tables below.

## Questions about how code works, low effort

"Famous" is seven questions about VS Code, Excalidraw, Django, Tokio, OkHttp, Gin and Alamofire. "New" is three questions about projects that began in October 2026 or later (UI SDK, DeepInfer and Kiri).

| | Questions | Cost | Tokens | Time | Tool calls | Expected parts named, without → with |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Claude, Opus 5.6 | new | **-41%** | **-45%** | **-25%** | **-47%** | 40% → 38% |
| | famous | **-30%** | **-21%** | **-28%** | **-67%** | 89% → 87% |
| Codex, Sol | new | **-7%** | **-20%** | **-5%** | **-33%** | 10% → 6% |
| | famous | +2% | **-6%** | **-8%** | **-31%** | 59% → **64%** |
| Codex, Astra | new | +30% | +16% | +4% | **-12%** | 14% → **22%** |
| | famous | +19% | **-6%** | **-3%** | **-32%** | 88% → **92%** |
| Vibe, Mistral 5 Flash | new | **-57%** | **-71%** | **-45%** | **-81%** | 60% → **64%** |
| | famous | **-33%** | **-50%** | **-17%** | **-73%** | 82% → **84%** |

The cost of each question on its own:

| | Claude | Codex, Sol | Codex, Astra | Mistral |
| --- | ---: | ---: | ---: | ---: |
| UI SDK (new) | **-30%** | **-22%** | +21% | **-38%** |
| DeepInfer (new) | - | +5% | +50% | **-63%** |
| Kiri (new) | **-51%** | **-3%** | +19% | **-71%** |
| VS Code | **-14%** | **-17%** | +34% | **-74%** |
| Excalidraw | **-33%** | **-6%** | +20% | **-47%** |
| Django | **-16%** | **-2%** | +9% | **-17%** |
| Tokio | **-16%** | +34% | +13% | **-68%** |
| OkHttp | **-67%** | **-15%** | +47% | **-13%** |
| Gin | **-15%** | +30% | +4% | +47% |
| Alamofire | **-46%** | **-9%** | +4% | **-60%** |

Claude named fewer parts on VS Code (92% → 79%) and UI SDK (50% → 33%). One or two names were missing in some answers, and some answers without freeCG missed the same ones. freeCG tells the agent to answer once it has enough, which may be a part of it.

## Find every caller

A script picked functions of TypeORM and VS Code at random, and the TypeScript compiler is the judge. Mean per question at low effort:

| | Functions × runs | Without | With | Change | Callers found, without → with |
| --- | ---: | ---: | ---: | ---: | ---: |
| Claude, Opus 5.6 | 8 × 2 | $0.19 | $0.12 | **-36%** | 100% → 100% |
| Codex, Sol | 7 × 1 | $0.025 | $0.016 | **-36%** | 97% → **100%** |
| Codex, Astra | 7 × 1 | $0.067 | $0.057 | **-14%** | 100% → 100% |
| Vibe, Mistral 5 Flash | 7 × 1, with freeCG 7 × 2 | $0.0056 | $0.0036 | **-36%** | 97% → 97% |

Claude and Codex ran this before the last fixes below, Mistral with them.

## Real changes

Claude also made eight real changes to poetry, scrapy, sqlfluff and Hono, twice with each tool. They are bug fixes and small features, judged by the tests of the original change:

| | Cost of all runs | Solved | Tool calls | Time |
| --- | ---: | ---: | ---: | ---: |
| Without a tool | $20.71 | 14 of 16 | 291 | 97 min |
| freeCG 3.0 | **$18.13** (-12%) | 14 of 16 | **242** | 93 min |
| SpannerCG | $18.76 (-9%) | 14 of 16 | 248 | 79 min |
| CodeGraph | $18.98 (-8%) | **15 of 16** | 247 | **69 min** |

All three tools were a little cheaper than none and solved about as much. **The three cannot be told apart with so few runs.** When an agent changes code, most of the cost is editing and testing, so finding the code saves less than it does for a question. freeCG ran later than the others, next to other tests on the same PC, so its time is not a fair comparison.

## High effort

Only the new projects, four runs per question and arm, with 3.0.0-rc.1 from before the fixes and the earlier line for Vibe:

| | Cost | Tokens | Time | Tool calls | Expected parts named, without → with |
| --- | ---: | ---: | ---: | ---: | ---: |
| Claude, Opus 5.6 | **-28%** | **-28%** | **-16%** | **-33%** | 38% → **52%** |
| Codex, Sol | -6% | -2% | -5% | **-12%** | 11% → 11% |
| Codex, Astra | +24% | +52% | +8% | +63% | 20% → 18% |
| Vibe, Mistral 5 Flash | **-32%** | **-48%** | -6% | **-61%** | 68% → **74%** |

Claude and Vibe save at high effort too. Astra looks further with freeCG and pays for it.

## What we fixed to get here

3.0.0-rc.1 saved Claude 6% on famous projects and cost the others 7 to 83% more. We looked at what the agents did after each answer, and changed this:

- **Rust functions inside of macros were missing.** Tokio wraps much of its code in macros such as `cfg_rt! { }`, and freeCG did not read them. It found 37% of the links there, and now 79%.
- **Answers left out what was asked for.** A named function or class was often cut although there was room, and room went to methods that nobody asked for. A file that was too long lost the note about what is left.
- **Answers were longer than needed.** They are about a fifth shorter for the same code.
- **Vibe lost time around freeCG.** It shows the model only the server's name, so each run began with two steps to look up the tool, about 19,000 tokens. It also cuts long results: when Mistral put several calls in one script, it had to fetch the same text again in parts. [The new line](agents.md#mistral-vibe) avoids both.

**Tried and dropped**

- **Only a list of files and symbols instead of code.** The first answer is less than half as long, but the agent then has to fetch the code. Mistral saved less than half as much with it (4 runs per question), and on Excalidraw, OkHttp, Gin and VS Code it used more tokens than without freeCG. It named slightly more of the expected parts (81% instead of 77%).
- **Telling Codex to read directly when it knows the code.** On raft and scrapy it used more tokens than without the rule, with both models (3 runs per question).

## How we tested, and the limits

- The agents were Claude Code 2.1.358, Codex 0.180.0 and Vibe 3.2.7, on Linux.
- They saw none of our own rules or settings, except for the line for Vibe.
- Four runs per question and arm, eight for Tokio without freeCG. A change is taken from the medians of each question and then averaged over the questions. A single run varies a lot. **Changes below about 10% mean little.**
- **The famous questions are no longer untouched.** We read the runs of all seven to find out what went wrong, and two fixes came straight from Tokio and Django. The three new projects were not used for a fix of the program, but the line for Vibe was chosen on all ten questions.
- **Expected parts** are names that a good answer should mention, chosen from the source before any run. They show whether an answer is complete, not whether each statement is right.
- **Tokens** are all text that the model reads and writes, including text it reads again from its cache. That text is 8 to 20 times cheaper than new text, so tokens and cost can point in different directions.
- The question about DeepInfer is missing for Claude. Its safety filter stopped it, with freeCG and without.

The [script](../baseline/agent-bench/run.py) asks all three agents. Raw data: [these runs](../baseline/final/agents-3.0-fixed.json.gz), [the real changes](../baseline/final/changes-3.0.json.gz) and [those of 3.0.0-rc.1, high effort and callers](../baseline/final/agents-3.0.json.gz). [The test of 1.0](release-candidate.md#agent-benchmark) also has other tools, and results of earlier versions are in the [history](history.md).
