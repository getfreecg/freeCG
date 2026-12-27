# Claude, Codex and Mistral Vibe with freeCG

Is an answer cheaper with freeCG, and as correct? We asked three agents with four models, each with its own search and read tools and with freeCG on top. **It saves most on code that the model does not know, such as your own, and on finding every caller. On famous open-source projects it saves little or costs more.** Part of that is a fault of freeCG that we found [after these runs](#a-fault-found-after-these-runs), and we do not know yet how much.

| Change with freeCG, low effort | Measured | Code newer than the model | Every caller of a function | Famous projects |
| --- | --- | ---: | ---: | ---: |
| Claude Code, Opus 5.6 | cost | **-34%** | **-36%** | **-6%** |
| Codex, GPT-6.2 Sol | tokens | **-9%** | **-25%** | +7% |
| Codex, GPT-6.3 Astra | tokens | +9% | **-15%** | +11% |
| Mistral Vibe, Mistral 5 Flash | tokens | **-49%** | median **-19%** | +83% |

Codex and Vibe report no cost, so tokens stand in for it. The answers were about as complete with freeCG as without, as the tables below show.

## Questions about how code works, low effort

Four runs per question and arm. "Famous" is seven questions about VS Code, Excalidraw, Django, Tokio, OkHttp, Gin and Alamofire. "New" is three questions about projects that began in October 2026 or later (UI SDK, DeepInfer and Kiri). None was used to tune freeCG.

| | Questions | Cost | Tokens | Time | Tool calls | Expected parts named, without → with |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Claude, Opus 5.6 | new | **-34%** | **-44%** | **-22%** | **-40%** | 33% → **40%** |
| | famous | **-6%** | +4% | **-16%** | **-52%** | 87% → 88% |
| Codex, Sol | new | - | **-9%** | 0% | **-21%** | 10% → 8% |
| | famous | - | +7% | 0% | **-16%** | 58% → **66%** |
| Codex, Astra | new | - | +9% | +2% | **-19%** | 14% → 13% |
| | famous | - | +11% | -2% | **-13%** | 88% → 89% |
| Vibe, Mistral 5 Flash | new | - | **-49%** | **-23%** | **-60%** | 60% → **65%** |
| | famous | - | +83% | +44% | +5% | 80% → **86%** |

## The same questions, high effort

Only the new projects, four runs per question and arm:

| | Cost | Tokens | Time | Tool calls | Expected parts named, without → with |
| --- | ---: | ---: | ---: | ---: | ---: |
| Claude, Opus 5.6 | **-28%** | **-28%** | **-16%** | **-33%** | 38% → **52%** |
| Codex, Sol | - | -2% | -5% | **-12%** | 11% → 11% |
| Codex, Astra | - | +52% | +8% | +63% | 20% → 18% |
| Vibe, Mistral 5 Flash | - | **-48%** | -6% | **-61%** | 68% → **74%** |

Claude and Vibe save at high effort too. Astra looks further with freeCG and pays for it.

## Find every caller

A script picked functions of TypeORM and VS Code at random, and the TypeScript compiler is the judge. Mean per question at low effort:

| | freeCG | Functions × runs | Without | With | Change | Callers found, without → with |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Claude, Opus 5.6 | 3.0.0-rc.1 | 8 × 2 | $0.19 | $0.12 | **-36%** | 100% → 100% |
| Codex, Sol | 3.0.0 | 7 × 1 | 58,477 | 43,928 | **-25%** | 97% → **100%** |
| Codex, Astra | 3.0.0 | 7 × 1 | 39,576 | 33,603 | **-15%** | 100% → 100% |
| Vibe, Mistral 5 Flash | 3.0.0 | 7 × 1 | 102,760 | 279,415 | +172% | 97% → 97% |

- With 3.0.0-rc.1, Codex and Vibe used 30 to 42% **more** tokens here (8 functions, 2 runs each). `freecg_explore` returned a lot of source around the callers, and the agents searched again. 3.0.0 returns every caller with the line of the call and nothing else.
- One run of Vibe took 1.5 million tokens, because the model wrote a checker of its own. Its median fell by 19%.

## Why the gain was larger with 1.0

With freeCG 1.0, Claude paid 40% less for the seven famous questions. Now it pays 6% less. For the most part Claude Code itself got cheaper: without freeCG, the question about Tokio cost $0.56 then and $0.25 now, and the one about Django $0.34 and $0.16. With freeCG five of the seven cost about the same as before, and two cost more (OkHttp and Alamofire). [The test of 1.0](release-candidate.md#agent-benchmark) also has other tools.

## A fault found after these runs

- **What was wrong:** when an agent opened a file that is too long for one answer, freeCG cut off its own note that says which lines are left. The agent had to find out by itself. Mistral Vibe gets the shortest answers and opens the most files this way.
- **What it means for the tables:** they were measured with the fault. The tests have not been repeated since the fix, so we do not know how much it changes.
- **What is still open:** the question about Tokio took more tokens with freeCG in all four models (+32 to +107%, medians). The cause is not known.
- We first wrote that famous projects save less because the models know them by heart. That may be one reason, but we did not test it.

## Codex and projects it knows

We tried a rule for Codex: read a file directly if you know where the code is, and use freeCG for the rest. It did not help. On raft and scrapy it used more tokens than without the rule, with both models, and on code it does not know it was no better (3 runs per question).

## How we tested, and the limits

- The agents were Claude Code 2.1.358, Codex 0.180.0 and Vibe 3.2.7. The main test used freeCG 3.0.0-rc.1.
- They saw none of our own rules or settings. Vibe had the [one line](agents.md#how-the-agent-should-use-it) that tells it to use freeCG, since it hardly does so otherwise.
- A change is taken from the medians of each question and then averaged over the questions. Four runs are few, and a single run varies a lot. **Changes below about 10% mean little.**
- **Expected parts** are names that a good answer should mention, chosen from the source before any run. They show whether an answer is complete, not whether each statement is right.
- **Tokens** are all text that the model reads and writes, including text it reads again from its cache.
- After a first trial we named the project in the three new questions, for every agent and arm, because some agents answered without opening it. That trial is not counted.
- The question about DeepInfer is missing for Claude. Its safety filter stopped it, with freeCG and without, so Claude has two new questions and the others three.
- An agent that changes code is not covered yet.

The [script](../baseline/agent-bench/run.py) asks all three agents. [Raw data](../baseline/final/agents-3.0.json.gz) of all runs. Results of earlier versions are in the [history](history.md).
