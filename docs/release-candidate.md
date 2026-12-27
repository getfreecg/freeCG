# Speed, agents and server

How fast freeCG is, what agents save with it and what a team server can do. Each section names the version that was measured. How many links are right has [its own page](../baseline/accuracy/README.md), and [the record](history.md) has older figures and the way to 1.0.

## Speed and size

Measured with the code of freeCG 3.0 (commit b22db73) on 27 December 2026 on an idle Windows 11 PC with 24 threads. Medians of 5 rounds for TypeORM and 3 for VS Code, with a new index each, and the tool order rotated. All tools answer the same names through their own MCP server.

| | freeCG | SpannerCG | CodeGraph 1.6.7 |
| --- | ---: | ---: | ---: |
| **VS Code (21,743 files)** | | | |
| Index | **20.3 s** | 151 s | 276 s |
| Peak memory of an index | **2.2 GB** | 9.8 GB | 12.2 GB |
| Index on disk | **1.2 GB** | 2.3 GB | 2.7 GB |
| First answer that has an edit | **1.3 s** | 10.9 s | 45.8 s |
| The same, first edit after a start | 2.0 s | 1.2 s | **1.0 s** |
| Answers before that without the edit | **0** | 44 | 907 |
| Peak memory while serving | 2.9 GB | 4.4 GB | **2.8 GB** |
| `explore` | **22 ms** | 8,846 ms | 460 ms |
| `callers` | 1.5 ms | 100 ms | 1.5 ms |
| `impact` | **1.6 ms** | 100 ms | 1.9 ms |
| **TypeORM (3,620 files)** | | | |
| Index | **1.2 s** | 6.3 s | 7.8 s |
| Peak memory of an index | **289 MB** | 1,662 MB | 1,266 MB |
| Index on disk | **56 MB** | 127 MB | 124 MB |
| First answer that has an edit | **0.24 s** | 0.64 s | 0.74 s |
| Answers before that without the edit | **0** | 270 | 276 |
| Peak memory while serving | **241 MB** | 467 MB | 479 MB |
| `explore` | **12.5 ms** | 172 ms | 24 ms |
| `callers` | 1.6 ms | 3.0 ms | **1.3 ms** |
| `impact` | 10.2 ms | 3.6 ms | **2.6 ms** |

- **Where others win:** `impact` on TypeORM is slower in freeCG, which follows more links there. On VS Code, CodeGraph uses slightly less memory while it serves. The first edit of VS Code after a start is faster in both others, and every edit after it much slower. On Hono all small lookups take about 1 ms in every tool.
- **Against [freeCG 1.0](history.md#speed-of-10):** the first index takes less than half the time, and an edit of VS Code half. `explore` got slower, 14 to 22 ms on VS Code and 9 to 12.5 ms on TypeORM.
- freeCG waits for its index, so no answer is out of date. The others answer at once from the old index, and the table counts those answers over all rounds.
- CodeGraph crashed once while it indexed VS Code. That run was repeated.
- SpannerCG and CodeGraph ran without their background service, so that every round started fresh.
- [Raw data](../baseline/final/speed-3.0.json.gz), with Hono and every single time.

## Agent benchmark

**This is the test of freeCG 1.0**, and the only one with other tools. Claude Code has become cheaper by itself since then, so the savings are smaller now. [The test of 3.0](agent-tests.md) has Claude, Codex and Vibe.

Seven questions about seven open-source projects, asked by `claude -p` with Opus 5.6 at low effort, four times for each tool. The questions and projects are those of the CodeGraph README and were not used for tuning. Average change of the medians against an agent that only has search and read tools:

| | freeCG | SpannerCG | CodeGraph | Tectum (2 projects) |
| --- | ---: | ---: | ---: | ---: |
| Time | **-28%** | +6% | -8% | -2% |
| Cost | **-40%** | -14% | -12% | -6% |
| Tokens | **-21%** | +27% | +3% | -8% |
| Tool calls | **-68%** | -21% | -34% | -10% |
| Expected parts named in the answer (87.5% without a tool) | 87.5% | **89.3%** | 86.3% | see below |

Median time and cost of a question:

| | No tool | freeCG | SpannerCG | CodeGraph | Tectum |
| --- | ---: | ---: | ---: | ---: | ---: |
| vscode | 26 s, $0.34 | 20 s, $0.26 | 55 s, $0.32 | 33 s, $0.37 | - |
| excalidraw | 34 s, $0.69 | 26 s, $0.48 | 31 s, $0.68 | 29 s, $0.59 | 32 s, $0.61 |
| django | 29 s, $0.34 | 19 s, $0.21 | 26 s, $0.28 | 23 s, $0.40 | 30 s, $0.34 |
| tokio | 33 s, $0.56 | 22 s, $0.33 | 28 s, $0.40 | 30 s, $0.44 | - |
| okhttp | 22 s, $0.27 | 16 s, $0.08 | 19 s, $0.23 | 20 s, $0.23 | - |
| gin | 16 s, $0.14 | 12 s, $0.09 | 16 s, $0.13 | 12 s, $0.09 | - |
| alamofire | 28 s, $0.44 | 21 s, $0.26 | 23 s, $0.36 | 26 s, $0.35 | - |

- **On the two projects of Tectum,** Excalidraw and Django, freeCG took 30% less time and cost 35% less than no tool. The answers named 85% of the parts with Tectum, 88% with CodeGraph, 90% with freeCG, 92% with SpannerCG and 94% without a tool.
- **The answers are about equally complete, with a tool or without.** Every question has six names that a good answer should mention. On Excalidraw the agent without a tool named 22 of 24 and with freeCG 20. This does not measure wrong statements.
- The questions ask how something works, which an agent can also find by searching. Questions where a missed caller gives a wrong answer, such as what a change breaks, were not tested.
- The average question took $0.40, 27 s, 150,000 tokens and 11.9 calls without a tool, and $0.24, 19 s, 117,000 tokens and 4.1 calls with freeCG. Tokens include text read again from the cache. The runs did not record how they split into input, cached text and output. The script does now.
- SpannerCG costs less than no tool but takes longer, mostly because of VS Code.
- Four runs per question are few, and the cost of a single run varies a lot. Small differences mean little.
- The report of the script flags 5 runs without a tool for a graph tool in a shell command. They only used `grep`, `sed` and the like in a folder with `codegraph` in its path.
- [Raw data](../baseline/final) of all 120 runs. They cost $43.

## Team server

- One server on 2 CPUs and 4 GB answered 8 clients with 2,230 answers per second over a minute, p95 9.4 ms and no errors. During a publication it answered 4 clients with 1,937 per second, p95 5.9 ms. Four requests were rejected at the switch to the new generation, which is intended, and the clients asked again. Server, publisher and PostgreSQL together peaked at 739 MB ([data](../baseline/drills/load.json)).
- An answer that the server has kept takes 0.56 ms instead of 1.04 ms, and four clients get 5,272 of them per second instead of 3,223, for 4 MB more memory ([data](../baseline/final/answers-pg.json.gz), edges of this repository, Windows, 3 rounds, not an idle PC). Access and the visible generation are checked each time, so a kept answer is never out of date. It is on by default and uses at most about 64 MB. Agents rarely repeat a question: in the benchmark above no run sent the same call to freeCG twice. The gain is for several people who ask alike.
- The server of 1.0 answers 8 connections at a time. Up to 32 more wait, for 3 seconds at most. Any beyond that are refused.
- Publishing a one-file commit of TypeORM writes about 2 MB, before 482 MB. 20 generations take 108 MB, before 2.2 GB. Generations that were published before the upgrade stay full copies until they are deleted.
- With source files stored, a commit of one file in TypeORM publishes in 2.6 s, before 11.0 s, and the first publication in 5.8 s, before 13.2 s. Six generations need 20 MB for source files, before 120 MB. Measured with `baseline/drills/commits.py` on Linux, twice each. 0.3.0-beta.1 still has the old behaviour.
- SpannerCG's own server mode needs Google Spanner. No figures for it are published here.

## CSR

An optional copy of the call graph in memory, measured with 1.0. **Decision: CSR stays optional. Direct SQLite reads remain the default.** On a team server with a lot of traffic, CSR is worth turning on.

Each mode got the same calls in 5 fresh sessions per scenario, without errors. The table is for an existing snapshot without edits:

| Graph | Links | p50 direct / CSR | p95 direct / CSR | Peak memory direct / CSR |
| --- | ---: | ---: | ---: | ---: |
| This repository | 62,249 | 1.2 / 1.1 ms | 5.5 / 4.4 ms | 295 / 318 MB |
| Synthetic | 1,234,154 | 7.9 / 7.7 ms | 192 / 102 ms | 815 / 1,174 MB |
| VS Code | 2,807,622 | 2.0 / 1.9 ms | 124 / 96 ms | 2,818 / 3,762 MB |

- **Without a snapshot CSR is slower.** A session on VS Code took 25.1 s instead of 15.7 s while the snapshot was built beside the calls.
- **With two edited worktrees** of VS Code, CSR peaked at 4.8 GB against 2.9 GB.
- **PostgreSQL:** with a finished snapshot, p50 fell from 1.05 to 0.73 ms, and four clients got 4,470 answers per second instead of 3,129. That took 25 MB more memory and 1.2 s at the start, on the graph of this repository.

## Against Tectum

[Tectum](https://github.com/078sky/tectum) 0.1.0 maps TypeScript, JavaScript and Python for agents and checks design rules, which freeCG does not. Its map has calls and no other links. Scored in 16 of the projects above, for calls in the files that Tectum scans:

| | freeCG | Tectum | CodeGraph | SpannerCG |
| --- | ---: | ---: | ---: | ---: |
| Python, correct | 99.9% | 99.9% | 98.5% | 81.2% |
| Python, calls found | 98.3% | 42.3% | 76.5% | 70.0% |
| TypeScript, correct | 100.0% | 100.0% | 98.2% | 79.3% |
| TypeScript, calls found | 83.0% | 68.9% | 72.2% | 65.9% |

Correct covers all links that a tool has, so for Tectum it is about calls alone. Between 0.4% and 8% of its TypeScript calls lead to inner functions that could not be matched, depending on the project. In Hono, Tectum finds as many calls as freeCG (72.8% and 72.7%). Tectum's map of VS Code failed, also with 24 GB of memory. [Scripts](../baseline/tectum).

## Decisions

- SQLite stays the local store. LMDB read faster but had slower commits, without a gain end to end ([decision](../baseline/DECISIONS.md)).
- A store of our own is not needed: naming symbols by number made the SQLite index 4 to 5 times smaller.

## Repeat it

```sh
python baseline/accuracy/score.py              # see baseline/accuracy/README.md
python baseline/speed.py TOOLS.json WORK REPO...
python baseline/traversal_bench.py freecg REPO WORK
node rust/postgres/traversal.cjs REPO OUT.json
python baseline/agent-bench/run.py ask TOOLS.json WORK --out FILE
python baseline/drills/local.py --help         # and team.py, load.py
```
