# What was built and measured

The record behind the [progress tracker](../PROGRESS.md), by topic: what changed, what was measured and what went wrong. Each entry was true for the version that it names. "The reference" is SpannerCG, a TypeScript program, at commit b4f30132ff1c80596efc96154861bfd3c344b17d.

## Comparisons between versions

- **2.0.0 against the published 1.2.2**, commit 4db9229, both at idle priority on 6 of 24 threads of a Windows PC in use, medians of alternating rounds of `baseline/large_project.py measure` (3, for VS Code 2). Edits are asked for with `freecg_status` in one server (TypeORM 21 later edits, VS Code 5). Worse: VS Code answers 4% later after an edit, OkHttp takes 4% longer to index, and the Windows program grew from 110.4 to 113.1 MB.

  | | 1.2.2 | 2.0.0 |
  | --- | ---: | ---: |
  | First index of TypeORM | 2.52 s, 273 MB | 2.50 s, 246 MB |
  | Django | 4.33 s, 586 MB | 4.37 s, 524 MB |
  | OkHttp | 1.40 s, 245 MB | 1.45 s, 236 MB |
  | Tokio | 1.24 s, 157 MB | 1.24 s, 146 MB |
  | VS Code | 51.9 s, 2,644 MB | 50.6 s, 2,041 MB |
  | Cache of VS Code on disk | 1,109 MB | 1,119 MB |
  | Later answers after an edit, TypeORM | 0.42 s | 0.42 s |
  | Later answers after an edit, VS Code | 5.56 s | 5.81 s |
  | Peak memory while editing VS Code | 3,710 MB | 3,568 MB |
- **1.2.0 against the published 1.1.0**, both at idle priority on 6 of 24 threads of a Windows PC in use, medians of alternating rounds (5 for TypeORM, 3 for VS Code). Only their ratio counts. VS Code takes 3% longer to index and up to 6% more memory, partly for its pages, style sheets and scripts, which 1.1.0 did not read:

  | | TypeORM, 1.1.0 | TypeORM, 1.2.0 | VS Code, 1.1.0 | VS Code, 1.2.0 |
  | --- | ---: | ---: | ---: | ---: |
  | Index with an empty cache | 2.48 s | 2.45 s | **48.5 s** | 50.1 s |
  | Peak memory of it | **259 MiB** | 267 MiB | **2,429 MiB** | 2,503 MiB |
  | Cache on disk | 58.7 MB | 58.9 MB | **1,089 MB** | 1,109 MB |
  | First answer after an edit | 0.53 s | 0.50 s | 7.23 s | **6.96 s** |
  | Later answers after an edit | 0.46 s | 0.43 s | 5.66 s | 5.62 s |
  | Peak memory while editing | 225 MiB | 224 MiB | **3,350 MiB** | 3,543 MiB |
- **Since 1.0**, all work together (272e8c6). Index of public projects on Windows, medians of 7 alternating rounds, 3 for VS Code, on a PC in use:

  | | Time, 1.0 | Time, now | Peak memory, 1.0 | Peak memory, now |
  | --- | --- | --- | --- | --- |
  | VS Code | 45.9 s | 29.4 s | 3.06 GB | 2.69 GB |
  | TypeORM | 2.72 s | 1.65 s | 252 MB | 282 MB |
  | OkHttp | 1.82 s | 1.26 s | 244 MB | 252 MB |
  | Hono | 0.70 s | 0.67 s | 136 MB | 136 MB |
  | Rich | 0.45 s | 0.35 s | 97 MB | 78 MB |
  | Mathlib | 21.4 s | 9.2 s | not compared | not compared |

  A Lean project with over 100,000 files, single run on Linux: the index takes 4 minutes and 14 GB, where 1.0 was stopped at 42 GB. The first question takes 9 s, the next 2 s. An edit takes 1.6 s, then 0.7 s, with 1.2 GB. The first of these builds linked everything again for a new file that declares a common name such as `main`, if a file of another language had that word. An index with three such files took 55 s and 23.7 GB. From v58 on it takes 7 s and 1.2 GB.

## The first index and memory

- **Memory of large projects in Java, C# and C, 3.2.0** ([#91](https://github.com/getfreecg/freeCG/issues/91)). While all files are linked, the largest part of the memory held what each file says about its expressions, as trees of values. Java, Kotlin and Scala now keep that in a temporary file and decode it into small rows. C, C++, C#, Dart, Swift and VB.NET read it in place in its compact form, as TypeScript already did. 3.1.0 against this change, one run each, 6 threads at idle priority of a Windows PC in use (`large_project.py measure`):

  | | Files | Peak memory | Time |
  | --- | ---: | ---: | ---: |
  | Linux kernel, in C | 73,940 | 9.9 to 8.2 GB | 147 to 142 s |
  | Elasticsearch, in Java | 39,701 | 6.7 to 4.6 GB | 62 to 60 s |
  | .NET runtime, in C# | 46,312 | 5.4 to 4.2 GB | 98 to 97 s |
  | Godot, in C++ | 10,485 | 1.9 to 1.7 GB | 26 to 22 s |
  | Flutter, in Dart | 11,973 | 1.8 to 1.4 GB | 28 to 24 s |

  A server that answers after edits needs less too, with six edits in one server: at most 7.3 to 5.3 GB on Elasticsearch, 4.7 to 3.6 GB on the .NET runtime, 1.7 to 1.4 GB on Godot and 1.6 to 1.3 GB on Flutter. Later edits of Elasticsearch take 4.4 s, before 5.0 s. The others take as long as before. All five graphs are the same, row by row, and 540 random edits in 9 projects gave what a fresh index gives. Memory still grows with the project, because all files are linked in one piece.
- **First index of many files, after 2.0.0** ([#91](https://github.com/getfreecg/freeCG/issues/91)). One thread stores the parsed files, and it put each one at a random place of the cache. On an invented Lean project of 120,000 files the parsing threads waited for it 71% of the time. New files are now appended. Both versions in turn, 6 threads at idle priority of a Windows PC in use (`baseline/large_project.py measure`), every run:

  | | 2.0.0 with #92 | Now |
  | --- | ---: | ---: |
  | Invented Lean project | 136.6, 156.8 s | 113.4, 119.3 s |
  | VS Code | 52.1, 52.7, 50.8 s | 47.8, 49.5, 51.5 s |
  | TypeORM | 2.80, 2.76, 2.56 s | 2.47, 2.43, 2.55 s |

  Peak memory is the same, and so is every row of the three graphs. VS Code gains little because its parsing threads are busy, not waiting. The cache has a new name, so files can be parsed once more after the upgrade, and the old cache stays for 7 days.
  Then the end of the first index was shortened: the checkout is scanned while the index is written, the words of the nodes are indexed while links are made, the tables are checked on three threads and the database is hashed twice instead of three times. Every run, before and after: invented project 124.0, 124.3 s to 115.9, 113.9 s, VS Code 50.9, 50.7, 48.7 s to 48.9, 48.1, 47.4 s, TypeORM 2.60, 2.60, 2.40 s to 2.49, 2.41, 2.30 s. Memory is the same within 2%, and so is every row. The words of VS Code and TypeORM were compared as well. The check no longer looks for pages that two tables share or that nobody uses.
  The invented project of these runs kept each file as a single object, which Git reads far slower than the pack of a clone. Packed, it takes 124.5 and 128.1 s without the two steps above, and 97.2 and 100.4 s with them. `large_project.py make` now packs it.

  Then each file is parsed once. Before, its symbols, types and other facts each parsed it again. VS Code went from 47.1, 47.5, 47.2 s to 41.0, 41.2, 40.8 s, and 127 smaller projects in many languages together from 72.0 to 64.2 s. All 128 graphs are the same, row by row. The packed invented project gains nothing from that, Lean has its own scanner. Nodes now go straight to the thread that writes them: invented project 102.8, 103.8 s to 101.0, 100.5 s, VS Code 42.5, 42.3, 41.0 s to 41.7, 40.8, 40.6 s. Far less than the waiting times had promised. Asking Git for all files ahead gained nothing and was left out.
  The index of the ids of nodes is made after the nodes: invented project 96.3, 95.5 s to 94.2, 94.3 s, the other projects the same.

  An agent gets the places of the names it asks for as soon as all files are read. In one run each, `freecg_search` first answered after 43 s instead of 95 s on the invented project, and after 25 s on VS Code, whose index took 40 s. The answer says that links and uncommitted edits are missing. The whole index takes as long as before (94.2, 94.1 s against 93.8, 94.3 s). Only the server that makes the index can answer early. A command in a terminal still waits.

  A profile of VS Code then showed several walks over the same syntax tree. The search for factories now walks it once instead of twice, uses of constants are looked up in one list instead of one walk per function, wide nodes read their children in order, and field names are compared once per grammar. VS Code took 40.8, 40.6 and 40.9 s before and 38.5, 38.3 and 38.0 s after. 127 smaller projects took 62.5 s before and 61.8 s after in total, two runs each. All 128 graphs are the same, row by row.

  On the invented project one thread after the other had to finish alone after the links were found. The full-text index is now made in a database of its own while files are parsed, and copied. The other indexes of the nodes are made while links are found. The new database is opened without the locks of SQLite for several threads. The cache of parsed files no longer waits for the disk at each commit: a power cut can take the last files, which are then parsed again. The invented project took 93.1 and 93.7 s before and 81.8 and 81.5 s after, VS Code 39.2 and 38.4 s before and 37.8 and 36.8 s after, and 127 smaller projects 61.2 s before and 59.4 s after in total, the better of two runs each. Peak memory rose from 3.15 to 3.35-3.38 GB on the invented project and from 2.09 to 2.12-2.14 GB on VS Code. All graphs are the same, row by row, and 400 full-text questions had the same answers on VS Code. Reading the database through memory maps gained nothing and is left out.

  Linking then needed less memory: large tables hold the number of a node instead of its ID, and the names of Lean declarations are compared with their node instead of copied. Peak memory of five runs each on a PC in use: invented project 3.33-3.50 GB before and 2.90-3.06 GB after, VS Code 2.08-2.13 GB before and 2.02-2.06 GB after. The times varied too much to tell a difference (83 to 123 s and 38 to 67 s, both versions). 127 smaller projects took 68.8 s before and 69.5 s after in total, the better of two runs each. All 129 graphs are the same, row by row. Tried and left out, as the peak did not fall: other settings of the allocator, giving its memory back between steps, copying what stays into one thread, and keeping parsed Lean files packed until all are read (3.35 GB became 3.53 GB).
- **The first index of very large projects** is the first goal of 3.0 ([#91](https://github.com/getfreecg/freeCG/issues/91)). In a terminal, commands now show the step and the time after 2 s.
- **Memory of large Lean projects, 2.0.3** ([#91](https://github.com/getfreecg/freeCG/issues/91)). While all files are linked, the facts of Lean files take most of the memory. Each place in a file had a list of all namespaces that are open there. It now names an earlier list and has only what is new. Four small numbers of each type are held in one. The stored files stay as they were, so no index has to be made again. On an invented project of 60,000 files (`large_project.py make DIR --files 60000 --opens 8 --short-lines 250`, then `measure`), one run each: peak memory 2.12 to 1.82 GB, 59 and 62 s. Projects with many `open` lines and long files gain more. The graph stays the same, row by row.
- **Start of a new process in large projects, 2.0.3** ([#91](https://github.com/getfreecg/freeCG/issues/91)). Each new process read the whole index to compare its checksum and every source file to find edits. It now remembers sizes, times and file numbers and reads only what differs ([what a new process reads](../rust/overlay/README.md#what-a-new-process-reads)). On a large real project under Linux, 4 cores, `freecg status` took 10.1 and 10.0 s and takes 2.1 to 2.4 s. With the files not in memory it took 27 s and takes 5.0 s, one run each. Windows still reads all source files once per process.
- **End of a command in large projects, 2.0.3** ([#91](https://github.com/getfreecg/freeCG/issues/91)). A command read the ids of all symbols only to count them, or for nothing, and freed the memory of all files before it ended. After an edit of the .NET runtime (46,312 files) `freecg status` took 8.6 and 9.0 s and takes 7.8 and 8.2 s, two runs each. Without an edit it took 2.6 s and takes 2.5 s, one run each. Flutter after an edit: 2.6 to 2.3 s. A large real Lean project on Linux, 4 cores, without an edit: 2.6 to 4.1 s and now 1.6 to 2.2 s, six runs each.
- **Smaller tables for Lean links, 2.0.3** ([#91](https://github.com/getfreecg/freeCG/issues/91)). While Lean files are linked, each list of what is open at a place had its own copy of all `open` clauses. A clause is now kept once and the lists point to it. The types of declarations are found through a small list per file instead of a table of all of them. On a large real project the peak memory of the first index is 11% lower, and the time is the same, one run each. The invented project of 60,000 Lean files has few such lists and hardly shows it: 1.84 to 1.81 GB. Its graph is the same, row by row.
- **Read Lean files faster, 2.0.3** ([#91](https://github.com/getfreecg/freeCG/issues/91)). The tokens of a file went over the same text several times, and each use of a name wrote its facts as JSON text and searched its places backwards. The full-text index was merged again and again while it was made; it is now written in larger parts. Invented project of 60,000 Lean files (`large_project.py make DIR --files 60000 --opens 8 --short-lines 250`, then `measure --phases`), at idle priority: the parse step 33.7 and 33.9 to 28.2 and 27.8 s on 6 threads, 45.7 to 37.8 s on 4, the whole first index 62 to 55 s in one run each. A real project gained less, about 10% of its parse step. What got worse: peak memory 1.82 to 1.91 GB. The graphs of the invented project, Flutter and the .NET runtime stay the same, row by row, and so do the answers of the full-text index to seven searches. Then each declaration no longer writes all `open` clauses as text to find their number, a repeated use of a name finds its facts without writing them, and words are counted at one speed in lines with symbols outside ASCII. That project hardly shows it, with a parse step of 26.6 and then 24.5 s in one run each. On a large real project the parse step took 15% less time and the whole first index 10% less, one run each, with the same peak memory within 1%. The graphs and the words of the three projects stay the same.
- **Large Rust projects, 2.0.2** ([#91](https://github.com/getfreecg/freeCG/issues/91)). For each use of a name, freeCG walked through all globs again: 248 million steps for `compiler` and `library` of the Rust repository. Where a glob leads is now found once, impls are looked up by their type, and a type no longer depends on which file asks first, so the pass on one thread is gone. From 4,096 files on, an edit that other files cannot see links only the edited files. All Rust files are linked if the code changes what the name of a crate means, or if a `Cargo.toml` changes. 6 threads at idle priority of a PC in use, one run each (`large_project.py measure`): the two folders alone (4,593 files) 98 to 7.4 s, rust-analyzer 4.0 to 2.7 s, Cargo 1.8 to 1.4 s, with the same graphs row by row. The whole repository (41,452 indexed files) was stopped after 10 minutes before and now takes 22 s with a peak of 1.5 GB. In one server, its first edit takes 6.0 s and later ones 3.6 s, 2.0 s of that for linking, mostly the types of all declarations. 540 random edits on parts of three Rust projects and on this one gave the graph of a fresh index.
- **Large C and C++ projects, 2.0.2** ([#91](https://github.com/getfreecg/freeCG/issues/91)). For a name that a header only declares, such as `struct device;`, freeCG went through all declarations of that name for each file. It now has a table of the definitions. One type that is nested too deep sent a whole C++ project to one thread. A result no longer depends on what was asked before, so that is gone. Which files see each other is shared by all threads. 6 threads at idle priority of a PC in use, one run each (`large_project.py measure --phases`): linking took 139 and now takes 14 s on Linux (73,940 indexed files) and 15.8 and now 4.4 s on Godot (10,485 files). The whole index of Linux was stopped at 386 s, while it linked for a second time, and now takes 150 s. Its peak stays high, 9.8 GB. It links twice because a checkout on Windows has 13 files that differ from the commit. Part of Linux (16,484 files) gives the same graph row by row. Godot has 13 more links of 1.8 million and loses none; the overloads among those that were looked at are the right ones. The graph has version 73. 180 random edits on parts of both projects gave the graph of a fresh index.
- <a id="ruby-and-memory"></a>**Large Ruby projects, and less memory for a first index** ([#47](https://github.com/getfreecg/freeCG/issues/47), for 2.0). Three things in Ruby grew faster than the files: the set of files that each file requires, a module that many files reopen, such as `module App`, and the same method looked up again and again. Files that reach the same files now share one set, large modules have an index, and a lookup is remembered if a repeat would give the same answer. For all languages, parsed files wait in their stored form until all are read, lists and objects that nobody changes take one block of memory instead of two, and SQLite gives its large cache back after the nodes. The graphs of 127 projects, Rails, RuboCop, Spring and VS Code are unchanged, row by row (10.97 million rows). `baseline/differential.py` with 40 steps on TypeORM and OkHttp gave the graph of a fresh index each time. Medians of alternating runs of `baseline/large_project.py measure`, on 6 threads at idle priority of a Windows PC in use, before and after both changes:

  | | Rounds | Time | Peak memory |
  | --- | --- | --- | --- |
  | Ruby, 2,000 files with one shared module | 3 | 6.7 to 1.5 s | 0.18 to 0.10 GB |
  | Ruby, 8,000 files with one shared module | 1 before, 6 after | 101 to 5.3 s | 1.49 to 0.26 GB |
  | Ruby, 2,000 files | 5 | 1.21 to 1.17 s | 0.10 to 0.08 GB |
  | Ruby, 8,000 files | 5 | 4.9 to 4.1 s | 0.27 to 0.23 GB |
  | Rails | 3 | 17.4 to 8.3 s | 0.49 to 0.43 GB |
  | VS Code | 5 | 54.2 to 50.8 s | 2.64 to 2.04 GB |
  | Spring | 3 | 11.3 to 11.3 s | 1.50 to 1.21 GB |
  | TypeORM | 5 | 2.53 to 2.50 s | 0.28 to 0.24 GB |

  Four times the Ruby files now take 3.5 to 3.6 times as long. The invented Ruby projects come from [shared_names.py](../baseline/shared_names.py), with `ruby` and `ruby=`. VS Code took between 50 and 57 s in both versions, so its time is the same rather than better. Edits in a running server are not slower: VS Code 5.6 to 5.4 s, TypeORM 0.43 to 0.43 s. Worse: parsed files take more space in the temporary folder during an index, and `value.rs` has some `unsafe` code for its lists. TypeORM saves only 12%, as little of its memory is parsed files. An edit still peaks at 3.6 GB in VS Code (3.7 before).
- **Memory of a server that waits, 2.0.2.** After five minutes without a request it gives back what only makes the next edit faster: 1.70 to 0.16 GB on Home Assistant after some edits (measured with a pause of 15 s). The next edit then takes as long as the first one after a start, 4.8 instead of 2.0 s there.
- **Large projects in other languages.** A call of a method name that thousands of classes share visited all of them, and TypeScript also made one table again for each thread and part. Long lists now have indexes by scope, owner and type, and the threads share the table. Scripts were linked in parts, which overlapped. That is [no longer needed](#edits-in-large-projects). The graphs of 127 projects, VS Code and 17 kinds of invented projects are unchanged, row by row. 42 runs of random edits on Hono, tokio-util and six invented projects gave the graph of a fresh index. So did 8 on TypeORM, before a last change that only touches Rust. Medians of alternating rounds on a Windows PC in use, before and after (`python baseline/shared_names.py DIR LANGUAGE FILES` makes the invented projects):

  | | Link the calls | Whole index | Peak memory of an index |
  | --- | --- | --- | --- |
  | TypeScript, 2,000 files | 0.68 to 0.07 s | 1.96 to 1.31 s | 0.22 to 0.18 GB |
  | TypeScript, 8,000 files | 14.3 to 0.5 s | 19.4 to 5.5 s | 0.55 to 0.39 GB |
  | Python, 8,000 files | 63.7 to 1.0 s | 67.9 to 5.0 s | 0.47 to 0.46 GB |
  | C#, 8,000 files | 19.2 to 3.0 s | 24.1 to 7.7 s | 0.54 to 0.51 GB |
  | Rust, 8,000 files | 5.2 to 0.2 s | 8.4 to 3.4 s | 0.30 to 0.33 GB |
  | C++, 8,000 files | 3.1 to 0.7 s | 6.7 to 4.2 s | 0.33 to 0.33 GB |
  | Java, 8,000 files | 1.9 to 2.0 s | 6.1 to 6.3 s | 0.61 to 0.62 GB |
  | VS Code | 5.8 to 2.6 s | 35.3 to 32.8 s | 2.80 to 2.86 GB |
  | TypeORM | 0.12 to 0.10 s | 1.69 to 1.68 s | 0.30 to 0.30 GB |

  An answer after an edit in a running server, medians of three rounds with five edits each:

  | | First edit | Later edits | Peak memory |
  | --- | --- | --- | --- |
  | VS Code | 8.1 to 5.1 s | 7.4 to 4.2 s | 3.49 to 3.56 GB |
  | TypeScript, 8,000 files | 13.6 to 0.9 s | 13.3 to 0.8 s | 0.66 to 0.49 GB |
  | TypeORM | 0.46 to 0.42 s | 0.39 to 0.33 s | 0.26 to 0.27 GB |

  Worse: the invented Rust project takes 9% more memory, though real Rust projects take the same, and Java was linear before and gains nothing. Linking Ruby took seven times as long for four times the files (0.11 to 0.78 s for 2,000 and 8,000 files), but the whole index four times (1.2 to 4.8 s). That is [solved since](#the-first-index-and-memory). An edit still links the whole project. What it takes to [keep links](../rust/overlay/README.md#keep-links-between-edits) is not built.
- **Many uncommitted files.** In a checkout with tens of thousands of files that were not committed, the first question of every process took 80 to 110 s and 5.5 GB, also with a complete cache, so an agent gave up after 60 s ([#48](https://github.com/getfreecg/freeCG/issues/48)). It now takes 7 to 10 s and 0.8 GB. With an empty cache it takes 34 s, before 119 s, and still 5.2 GB. Single runs on Linux on a PC in use.

## Speed of 1.0

The [current table](release-candidate.md#speed-and-size) replaced this one.

Measured with freeCG 1.0 (commit 61da6d7) on 22 December 2026 on an idle Windows 11 PC with 24 threads. Medians of 5 rounds with a new index each, and the tool order rotated. All tools answer the same 30 names through their own MCP server.

| | freeCG | SpannerCG | CodeGraph |
| --- | ---: | ---: | ---: |
| **VS Code (21,743 files)** | | | |
| Index | **46 s** | 143 s | 262 s |
| Peak memory of an index | **3.0 GB** | 10.2 GB | 12.7 GB |
| Index on disk | **2.0 GB** | 2.3 GB | 2.7 GB |
| First answer that has an edit | **2.5 s** | 10.7 s | 44.7 s |
| Answers before that without the edit | **0** | 75 | 1,461 |
| Peak memory while serving | 3.0 GB | 4.4 GB | **2.7 GB** |
| `explore` | **14 ms** | 8,524 ms | 452 ms |
| `callers` | **1.1 ms** | 98 ms | 1.5 ms |
| `impact` | **1.2 ms** | 98 ms | 1.9 ms |
| **TypeORM (3,620 files)** | | | |
| Index | **2.6 s** | 5.9 s | 7.6 s |
| Peak memory of an index | **260 MB** | 1,669 MB | 1,253 MB |
| Index on disk | **101 MB** | 127 MB | 124 MB |
| First answer that has an edit | **0.25 s** | 0.63 s | 0.93 s |
| Answers before that without the edit | **0** | 274 | 291 |
| Peak memory while serving | **259 MB** | 467 MB | 461 MB |
| `explore` | **8.9 ms** | 172 ms | 24 ms |
| `callers` | 1.2 ms | 2.7 ms | **1.2 ms** |
| `impact` | 9.3 ms | 3.1 ms | **2.4 ms** |

- **Where others win:** `impact` on TypeORM is slower in freeCG, which follows more links there. On VS Code, CodeGraph uses less memory while it serves. `callees` is about 0.3 ms faster in CodeGraph on TypeORM. On Hono all small lookups take about 1 ms in every tool.
- The first edit after a start is slower. On VS Code freeCG took 5.9 s for it. SpannerCG (1.4 s) and CodeGraph (1.5 s) were faster there, and much slower for every edit after it.
- freeCG waits for its index, so no answer is out of date. The others answer at once from the old index, and the table counts those answers.
- SpannerCG and CodeGraph ran without their background service, so that every round started fresh.
- Tectum on TypeORM: 12.2 s for its first map, 1.6 GB, 37 MB on disk, 1.1 s for a question and 12.4 s for one after an edit. It starts a new process for each command.
- [Raw data](../baseline/final/speed.json.gz) with Hono and the 95th percentiles.

## Edits in large projects

- **Edits of other files in large Lean projects, after 2.0.0.** One edited script made freeCG read and link every Lean file again ([how it works now](../rust/overlay/README.md#keep-links-between-edits)). On an invented project of 40,000 Lean and 200 Python files (`large_project.py make DIR --files 40000 --language lean`, then `measure --warm` after each edit of one Python file), three edits took 5.45, 5.64 and 5.36 s before and 2.17, 2.15 and 2.26 s now, with a peak memory of 1.78 to 1.81 GB before and 0.23 to 0.24 GB now. The first index is the same. The graphs are the same, also after 1,440 random edits on three projects mixed from Lean and Python, C, TypeScript, Go or web files, compared with a new index each time (`python baseline/differential.py`). 963 of the edits took a short way. These runs also found an error that was never released: after a Lean edit, the next script edit in a project of 4,096 to 32,767 files could lose links of Lean files.
- **Edits that add declarations in large projects, 2.2.0** ([#91](https://github.com/getfreecg/freeCG/issues/91)). From 4,096 files on, a new function, class or member links only its own file if no other file mentions the new names ([how](../rust/overlay/README.md#keep-links-between-edits)). A new process after each edit, 6 threads at idle priority of a PC in use, two edits each (`large_project.py measure --warm`): Flutter 6.1 and 6.2 s, now 2.8 and 2.7 s, and the .NET runtime 18.5 and 18.2 s, now 9.4 and 9.2 s. A changed or removed declaration still linked everything.
- **Edits that change or remove declarations in large projects, 2.3.0** ([#91](https://github.com/getfreecg/freeCG/issues/91)). From 4,096 files on, only files that mention the changed names are linked again ([how](../rust/overlay/README.md#keep-links-between-edits)). A new process after each edit, measured as below, one run each. Flutter: a new parameter 6.3 s, now 3.0 s; a renamed method 6.4 s, now 2.7 s. .NET runtime: a renamed method 19.4 s, now 7.7 s; a new parameter 18.9 s, now 11.0 s; `String` no longer sealed 18.1 s, now 8.9 s. An edit whose names are in more than a tenth of the files still links everything and takes longer than before: a new base for `StatelessWidget` in Flutter 6.1 s, now 6.6 s. The graphs are the same, also after more than 3,000 random edits in 11 projects (`baseline/differential.py`). PHP, Ruby, Lua and Objective-C still link everything.
- **Edits of comments, 2.3.0** ([#91](https://github.com/getfreecg/freeCG/issues/91)). No link depends on the comment above a declaration, but a change to one linked the whole project again. In the last 60 commits of 11 projects this was the only reason for 93 of 730 such files, 74 of them in valkey. Two edits each, measured as above: Flutter 9.7 and 8.1 s, now 4.9 and 4.4 s, and the .NET runtime 23.0 and 21.7 s, now 11.5 and 11.3 s. The graphs are the same, also after 1,020 random edits in 12 projects, about 470 of them of comments (`baseline/differential.py`).
- **First edit of a new process, 2.0.3** ([#91](https://github.com/getfreecg/freeCG/issues/91)). Only a running process knew the links from before, so the first edit in each new one linked all files. The index of a project of 4,096 files or more now stores them beside it ([what a new process reads](../rust/overlay/README.md#what-a-new-process-reads)). An empty line at the end of one file, a new process for each edit, 6 threads at idle priority of a PC in use (`large_project.py measure --warm --phases`): Flutter (11,973 files) 6.0 to 6.3 s before and 2.6 to 2.8 s now, .NET runtime (46,312 files) 18.3 to 19.9 s and 9.0 to 9.5 s. The graphs are the same row by row. Worse: the index takes 27 MB more on disk for Flutter (6%). Its time was 23.7 and 24.4 s, and 88.8 and 88.6 s on the runtime, one run each. An edit that other files can see still links everything.
- **Tables of C and C++, 2.0.3** ([#91](https://github.com/getfreecg/freeCG/issues/91)). After each edit, linking C built its tables for all files. The nodes by position and the names in functions and classes are now built for the files that are asked for theirs. Declarations were gone through once for each of 32 parts and looked up again to join them; now once, with what is needed noted while the file is read. For function pointers, headers with tables are now read on all threads, which alone saved nothing that could be measured. Their words are now searched once and not for each file that includes them, macros and functions are looked up with fewer steps, and a list of targets ends where no call can use more: 6.1 to 5.9-6.1 s. In one server, 6 threads at idle priority of a PC in use, one run each: later edits of Linux (73,940 indexed files) went from 7.5-7.7 to 6.1 s. The first index (137 and 142 s) and its peak memory (9.7 GB) did not get better. The graphs of Linux and Godot stay the same, row by row, and 360 random edits in C and C++ gave what a fresh index gives.
- **Links of files that stay the same, 2.0.3** ([#91](https://github.com/getfreecg/freeCG/issues/91)). After an edit in a large project, the links of all files were sorted by file and compared with the saved index. Now a file keeps its sorted links and checksums if its content, its own links and the links that others give it are the same, and no link goes to an edited file. In one server, 6 threads at idle priority of a PC in use, one run each: later edits of Linux (73,940 indexed files) went from 8.3-8.9 to 7.5-7.7 s, those of the .NET runtime from 4.3-4.5 to 3.8-4.1 s. The first edit after an index stays at 15.6 s on the .NET runtime. The server holds about 0.5 GB more on Linux, 7.9 GB between edits. The graphs of Flutter and the .NET runtime stay the same, row by row, and 360 random edits in C, C++, C#, Dart and Swift gave what a fresh index gives.
- **Steps for all files in C#, 2.0.3** ([#91](https://github.com/getfreecg/freeCG/issues/91)). Two steps ran for the whole project after each edit. For links that a framework rule could relabel, all declarations of the name were ranked first. Now the rule is asked first: 1.27 to 0.37 s on the .NET runtime (46,312 files). The type tables were built on one thread, 0.6 s of 1.5 s for the settings of all projects. They now use all threads. In one server, 6 threads at idle priority of a PC in use, one run each: later edits there went from 6.0-6.1 to 4.4-4.5 s, the first after an index from 16.7 to 15.6 s. The graphs of Flutter and the .NET runtime stay the same, row by row, and 180 random edits gave what a fresh index gives.
- **Edits of Python in large projects, 2.0.2** ([#91](https://github.com/getfreecg/freeCG/issues/91)). Python was linked on one thread, because a file that imports its own name decided for its folder. That is gone, so it runs on several, and from 4,096 files on an edit that other files cannot see links only the edited files. Home Assistant (22,568 files) in one server, 6 threads at idle priority of a PC in use, one run: a comment at the end of a file 8.9 s, now 4.1 s for the first edit after a start, and 8.5 to 1.5 s for the next. With all lines moved 9.0 to 1.9 s. First index, two runs each: 24.5 and 25.3 s, now 19.9 and 20.2 s. What got worse: its peak memory grew from 1.71-1.75 to 1.90-1.92 GB. The graphs of Django and Home Assistant are the same with several threads, and 900 random edits gave the graph of a new index. Edits that change a signature or a name still link all Python files, in 3.5 to 4 s there.
- **Edits of Java, Kotlin and Scala in large projects, 2.0.2** ([#91](https://github.com/getfreecg/freeCG/issues/91)). From 4,096 files on, an edit that other files cannot see links only the groups of 32 files that the edited ones are in. All are linked if the new code reaches other parts of a library jar. Projects of 32,768 files or more gave all memory back after each edit. Now only those that are mostly Lean do. Elasticsearch (39,701 files) in one server, 6 threads at idle priority of a PC in use, one run: a comment at the end of a file 12.9 s, now 12.4 s for the first edit after a start, and 13.1 to 6.0 s for the next. With all lines moved 13.0 to 6.1 s. The first index takes as long as before. What got worse: between edits the server holds about 5 GB there, before 0.4 GB. 900 random edits on gson, okhttp, upickle and a JHipster sample gave the graph of a new index.
- **Interfaces of Go in large projects, 2.0.2** ([#91](https://github.com/getfreecg/freeCG/issues/91)). To find what implements an interface, freeCG compared it with every struct, on one thread. It now looks only at the structs that have its rarest method, on several threads. Kubernetes (20,959 files), 6 threads at idle priority of a PC in use, one run each (`large_project.py measure`): first index 20.8 to 16.7 s, peak memory 1.23 and 1.24 GB. In one server, the first edit after a start took 8.2 s and takes 4.3 s. The graph is the same, row by row. An edit still links all Go files.
- **Edits of Go in large projects, 2.0.2** ([#91](https://github.com/getfreecg/freeCG/issues/91)). From 4,096 files on, an edit that other files cannot see links only the edited files. A new import in a function counts as hidden if the project already imports that path. All Go files are linked if the code shifts where a module seems to live. The search for these places runs on several threads. Kubernetes in one server, 6 threads at idle priority of a PC in use, one run: a comment at the end of a file 3.1 s for the first edit after a start and 2.2 s for the next, 2.2 s with all lines moved. The first index took 15.5 s. 800 random edits on gin and a mix of TypeScript and Go gave the graph of a new index.
- **Edits of C and C++ in large projects, 2.0.2** ([#91](https://github.com/getfreecg/freeCG/issues/91)). From 4,096 files on, an edit that other files cannot see links only the edited files. In one server, 6 threads at idle priority of a PC in use, one run each: later edits of Godot went from 5.7-5.9 to 2.1-2.3 s. The first after a start stays at 6.2 s. Edits of Linux (73,940 indexed files) take 14 to 15 s with 7.6 GB held: 5 s to link, mostly for the tables of all files, and the rest for the steps that always run for all files. 180 random edits on parts of both projects gave the graph of a fresh index.
- **Steps for all C and C++ files, 2.0.2** ([#91](https://github.com/getfreecg/freeCG/issues/91)). Each edit finds the calls through C function pointers again and builds the tables of all C and C++ names again. Both ran on one thread, and the first copied the macros of all headers for each file. They now run on all threads and look macros up where they are needed. In one server, 6 threads at idle priority of a PC in use, one run each: edits of Linux went from 14-15 to 8.2-8.4 s and later edits of Godot from 2.1-2.3 to 1.5-1.7 s. The first index of Linux takes 134 s, before 150 s. Memory did not change. Godot and part of Linux give the same graph row by row.
- **Edits of C#, Dart, Swift and VB.NET in large projects, 2.0.2** ([#91](https://github.com/getfreecg/freeCG/issues/91)). From 4,096 files on, an edit that other files cannot see links only the edited files. For that, the links of a file must not depend on which files were linked before it, so what a cycle or a limit cut short is now forgotten after each file. In one server, 6 threads at idle priority of a PC in use, one run each: Flutter (11,973 files) 4.9 to 1.7 s, the .NET runtime (46,312 files) 16 to 6.0 s. The first edit after an index still links all: 5.9 and 16.7 s. The graphs of both stay the same, row by row. 360 random edits on parts of the .NET runtime, Flutter and Alamofire gave what a fresh index gives.
- **Edits of scripts in large projects, after 2.0.0.** From 4,096 files on, an edit that other files cannot see keeps their links ([how](../rust/overlay/README.md#keep-links-between-edits)). VS Code on 6 threads at idle priority of a PC in use, medians of 9 edits after the first, second of two rounds: a line at the end of a file 5.73 to 2.23 s, a line at the top 6.42 to 2.79 s. The first round gave 5.79 to 2.22 s and 8.63 to 3.08 s. Peak memory is within 1% (3,425 and 3,432 MB). In four rounds of 240 random edits on TypeORM, Excalidraw and Vite (`python baseline/differential.py EXE SCRATCH --steps 60 --files 0 REPO...`) all graphs were those of a new index. The shortcut served 109 of these 960 edits. Smaller projects and other languages gain nothing.
- **Edits in more languages, after 1.2.0.** Java, Kotlin, Scala, C, C++, Objective-C, Go, C#, VB.NET, Dart and Swift are now resolved on several threads. The graphs of 157 projects stay the same, order included. After an edit, medians on 6 threads at idle priority: OkHttp 539 to 297 ms, Humanizer 378 to 243 ms, yaml-cpp 455 to 335 ms, Alamofire 244 to 214 ms, client_golang 105 to 97 ms. Worse: peak memory, by 42 MB in staxrip (218 to 260 MB) and by up to 10 MB in most others. Python, PHP, Ruby and Lua stay on one thread, where more gave no gain or another graph.
- **Edits in large PHP projects**, 2.4.0 ([#91](https://github.com/getfreecg/freeCG/issues/91)). From 4,096 files on, only files that mention what changed are linked again, as in most other languages. The types that one PHP file taught no longer affect the next, so PHP files are also linked on several threads. Symfony (14,692 indexed files), a new process after each edit, one run each: a new parameter 2.42 s, now 1.69 s; a new base class for `Request` 2.39 s, now 1.96 s; a renamed method 2.44 s, now 2.26 s; an edit in a method 2.47 s, now 2.11 s. In the first, linking itself fell from 0.71 to 0.06 s. The rest is reading files. The first index takes the same time (13.4 and 13.3 s), with 0.76 instead of 0.73 GB of memory. All 599,846 links are the same. 350 random edits in a part of Symfony gave the same graph as a new index, also with a new kind of edit that names another type in one place, which 200 edits in eight other projects passed too (`baseline/differential.py`). Ruby, Lua and Objective-C still link everything. All PHP files of Symfony link in less than a second, so the others wait until a project needs it.
- **Very large Lean projects.** From 4,096 files on, an edit reads and links only the files that its names or types can reach. It falls back to all files when a changed name comes from an attribute or a notation, or can be asked for without an import. Nodes are written while files are parsed, the linker keeps only what it reads of a Lean file, and `uses` wait in a temporary file. From 65,536 nodes on, eight readers share the scans of a question. The graphs of 137 projects are unchanged, row by row, 660 random edits on 18 projects gave the graph of a fresh index, and 635 answers on three projects are the same. On a busy Windows machine, before and after:

  | | 9,428 files (Mathlib) | 30,000 files (invented) | 35,680 files (4 Mathlibs) |
  | --- | --- | --- | --- |
  | Index | 12.9 to 11.2 s | 43 to 34 s | 62 to 49 s |
  | Peak memory of an index | 1.00 to 0.81 GB | 1.85 to 1.37 GB | 2.92 to 1.93 GB |
  | First edit in a server | - | 4.2 to 1.7 s | - |
  | Peak memory of that edit | - | 3.1 to 0.8 GB | - |
  | First question | 2.1 to 1.2 s | 5.0 to 2.3 s | - |

  Times of an index are medians of five alternating rounds for Mathlib and three for the four copies. The rest are single runs. TypeORM indexes in 1.64 s, before 1.77 s, but takes 242 MB, before 223 MB. Projects in other languages still link everything after an edit.
- <a id="edits-in-typescript"></a>**Edits in large TypeScript projects.** During the work on 1.1 later edits of VS Code became nearly three times as slow as in 1.0: 8.5 to 9.0 s, where 1.0 took about 3.0 s. The cause was one commit, 3c8ba92, which gives callback parameters their type. The work to save memory did not slow them. Each part of the scripts decoded the facts of the checker again, about ten times their stored size, and freed them afterwards. Now they stay in memory in a compact form that is read in place. A name that a file uses often is looked up once, links of a file share their description, and scans of all files that ran on one thread use all of them. What a thread knows of types no longer goes from one file to the next, so it cannot decide a link there. The graphs of 127 projects and VS Code are unchanged, row by row. In 40 runs of 40 random edits on TypeORM, Hono, Vue and Gin each step gave the graph of a fresh index. AFNetworking (Objective-C) did not in some runs, in 1.0 as well: of two equal properties in one file, any could be the target. It is the first one now, and 8 more runs on AFNetworking and Masonry are equal. Medians of three alternating rounds with five edits each in one server, on a Windows PC in use:

  | VS Code | 1.0 | Before this change | Now |
  | --- | --- | --- | --- |
  | First edit | 6.6 s | 5.0 s | 4.2 s |
  | Later edits | 2.9 s | 3.9 s | 2.7 s |
  | Peak memory of the server | 3.12 GB | 3.47 GB | 3.53 GB |
  | Memory of the server after the edits | 3.02 GB | 2.66 GB | 2.33 GB |
  | Peak memory of an index | not compared | 2.86 GB | 2.61 GB |
  | Link the calls in an index | not compared | 2.7 s | 1.3 s |

  "Before" already has the faster linking of the item above. A whole index of VS Code took 31.7 s before and 29.9 s now, which is within the noise. Worse: the peak of an edit is still 13% to 17% above 1.0. TypeORM gains less: later edits take 0.33 s, before 0.39 s and in 1.0 0.29 s.

  On the quiet PC, medians of three alternating rounds, 1.0.0 against commit 35e2550:

  | VS Code | 1.0 | 1.1 |
  | --- | --- | --- |
  | Index with an empty cache | 48.1 s | 26.8 s |
  | Disk space of the index | 1.9 GB | 1.0 GB |
  | First edit in a server | 6.1 s | 4.0 s |
  | Later edits | 2.6 s | 2.4 s |
  | Peak memory of the server | 3.12 GB | 3.64 GB |
  | Memory of the server after the edits | 3.0 GB | 2.4 GB |
- <a id="keep-links-study"></a>**Keeping links between edits, a study.** After an edit of a script all files are linked again. Whether to keep the links of files that an edit cannot reach was measured and is not built. The [design and the reasons](../rust/overlay/README.md#keep-links-between-edits) are with the overlay. 30 random single edits in each of VS Code (21,743 files) and TypeORM (3,620 files), one server each, every view compared with the baseline after renaming ids that only moved:

  | Edit | VS Code: other files with other links | TypeORM | VS Code: other files where only ids moved | TypeORM |
  | --- | --- | --- | --- | --- |
  | Statement in a body, 10 each | 0 | 0 | 0 to 163 | 0 |
  | New line at the top, 10 each | 0, and 1 or 2 files in 2 edits where a derived link names the line | 0 | 0 to 17 | 0 to 3 |
  | Added export, 5 each | 0 | 0 | 0 | 0 |
  | Renamed export, 5 each | 1, 2, 3, 3 and 25 | 1, 1, 2, 2 and 3 | 0 | 0 |

  Linking VS Code once asks 42.5 million questions: 19.0 million names and ids, 19.4 million files by path, 1.8 million modules and 2.2 million for derived links. Counting them and storing a hash for each did not change the time of an edit beyond its noise, and takes at most 0.7 GB. So a record of what each file asked is affordable. It is not built because about 190 places in the resolver ask, and one without a record gives a wrong graph.

  Two changes that cannot alter the graph are built. The baseline is read on up to eight threads, so the first edit no longer waits for it. A scan checks the files of the last list while Git makes the new one. Medians of three alternating rounds with five edits each in one server, 1.1.0 against commit 9c14024, both at idle priority on 6 of 24 threads of a PC in use, so the times are longer than above and only their ratio counts:

  | | VS Code, 1.1.0 | VS Code, now | TypeORM, 1.1.0 | TypeORM, now |
  | --- | --- | --- | --- | --- |
  | First edit | 8.9 s | 6.9 s | 0.53 s | 0.51 s |
  | Later edits | 6.3 s | 5.5 s | 0.45 s | 0.41 s |
  | Scan of a later edit | 0.35 s | 0.24 s | 0.11 s | 0.08 s |
  | Peak memory of the server | 3.55 GB | 3.69 GB | 0.24 GB | 0.24 GB |
  | Memory of the server after the edits | 2.21 GB | 2.25 GB | 0.24 GB | 0.24 GB |

  Worse: the peak of the first edit is 0.14 GB higher, because the baseline is in memory sooner. Of that peak about 1.4 GB is the cache file, which 16 threads map and Windows counts once for each. The private memory peaks at 2.95 GB. Reading the cache without the map lowers the peak to 2.4 GB but decodes in 2.6 s instead of 1.25 s, so it stays. All nodes and links of the 127 scored projects are those of 1.1.0. In 40 runs of 40 random edits on TypeORM, Hono and Gin each step gave the graph of a fresh index (`python baseline/differential.py EXE SCRATCH --steps 40 --jobs 3 REPO...`).

## Questions and answers

- **Files that a question names, after 1.2.0.** `freecg_explore` read a path as words and symbols, so a file with dots in its name could be missing from an answer that asked for it. Paths are now recognised first, also with a line or as absolute paths, and the file leads the answer. On the 47 tuning questions of `baseline/explore-eval` recall (0.759) and first file (0.660) are as before. Worse: the share of the answer that is in expected files is 0.427, before 0.434. The 22 recorded agent calls lose no file. Few of these questions name a file, so they show that nothing got worse, not how much better it is.
- **Questions in plain words**, from v68 on. The index keeps how often each word is in the text of each file, and `freecg_explore` ranks with it. On 151 held-out questions from public issues, recall rose from 0.472 to 0.624 and the first file is right in 0.377 instead of 0.265 ([results](../baseline/plain-questions/README.md)). 47 still show no expected file. Values of YAML, properties and JSON files are left out, as they can be secrets. The words of all other files are in the database, also in one that a team server gets. Nodes and links are the same as before in 12 of 12 projects.
  - What got worse: on the 47 older tuning questions the first file is right in 0.617 instead of 0.660. Medians of `freecg mcp`, old and new, on 6 threads: index VS Code 13.43 s and 13.22 s (3 runs), TypeORM 2.59 s and 2.59 s, okhttp 1.40 s and 1.43 s (9 runs). An answer after an edit takes 1.65 s and 1.63 s, 0.49 s and 0.49 s, 0.32 s and 0.35 s. Explore takes 162 ms and 150 ms, 42 ms and 43 ms, 30 ms and 36 ms. Size 304.0 and 307.5 MB, 58.9 and 59.6 MB, 27.4 and 28.0 MB. Peak memory is within 2%.
- **Questions that ask for several things**, after 2.5.0. Agents often put three or four questions into one query, and the file for one of them got lost. Each part is now ranked on its own as well. On 44 joined questions not used for tuning, 17.3% of the changed places are shown, before 13.6%, and a right file comes first in 61%, before 57%. Such a query takes about 20 ms longer. Agents were not tested with it. [Evaluation](../baseline/plain-questions/README.md#questions-that-ask-for-several-things)
- **Code outside of functions in a named file**, 2.4.0. For a long script and some words, such as `script.py stage colour`, `freecg_explore` showed only functions, or the first ones of the file if none fit. It now shows up to three blocks outside of all functions and types that have the words, such as the main loop. An agent had logged this at least six times. Recall on the 151 tuning questions and the nine of `baseline/agent-queries` is the same, and in the nine the share of text from expected files rose from 0.245 to 0.259.
- **Files that are named like symbols**, 2.4.0. For `audit_run.main`, where `audit_run` is a file, `freecg_explore` showed the function but also said that `audit_run` has no definition. The note is gone, and a file named without its ending is shown in a list of names. A document that does not exist, such as `docs/gone.md`, is now reported instead of leading to unrelated code. An agent had logged both many times. The 151 tuning questions and the nine of `baseline/agent-queries` give the same figures as before.
- **Files that are named and not indexed**, 2.1.0. An answer now says when a named file is in the project but of a kind that freeCG does not index, such as `limits.json` or `paint.vcxproj`, and when no file has the name. Before, it left the file out or called it a missing definition, and unrelated code could take its place. A file name inside of a longer one, such as `job.py` in `paint_job.py`, no longer cuts that one, which led to notes about names that nobody had asked for. Agents had logged these cases.
- **Earlier commits in answers to questions**, 2.1.0. People describe a problem in other words than the code, but often in those of an earlier commit, which also names the files. `freecg_explore` now reads the last 4,000 commits. Expected files shown: 0.696 to 0.732 on the old held-out questions and 0.672 to 0.730 on the 120 fresh ones, neither used to choose the settings. The first file is right in 0.411 instead of 0.377 and 0.367 instead of 0.325, which can still be chance ([results](../baseline/plain-questions/README.md#what-earlier-commits-say)). `git log` takes 0.3 to 0.4 s for them on Flutter and the .NET runtime, once in each process and for each new commit. The first question of a server took 74 and 71 ms on phpMyAdmin and takes 171 ms, 88 and 87 ms on Jellyfin and takes 214 and 196 ms. The next ones take as long as before. Worse: on the 98 questions of `explore-eval` three show an expected file less. The held-out set for 3.0 was not run.
- **More files in an answer to a question**, after v69. `freecg_explore` looks at the 12 files with the best words, also without an entry point, and shows up to twice as many files with less room each. On 120 questions about twelve projects that were not used before, scored once, recall rose from 0.546 to 0.663 (20 questions up, none down). 28 show no expected file, before 42. The first file is right as often as before, and answers are 2% shorter ([results](../baseline/plain-questions/README.md#more-files-with-less-room)). A question with a few names in it is no longer taken for a list of names.
  - What got worse: each file shows less of its text, and the share of an answer that is in expected files fell from 0.184 to 0.170. Agents were not tested with it. Recorded agent calls take 36.7 ms, before 35.5 ms. `node_id` in the question of #61 is still not shown.
- **Problems that agents logged, after 1.2.2.** A name that `@[to_additive]` or `@[to_dual]` makes, such as `Fin.sum_univ_castSucc`, was not found, though links to it were right. Now `explore`, `node` and `search` lead to the declaration that makes it (v69). In Mathlib that is 16,285 names. All 346,800 nodes and 2,173,614 links are the same, and the index grew from 317 to 318 MB. `search` says when nothing has the name it was asked for. A project that is open answers while another one is indexed. Every answer of the MCP server ends with the version, because a log named the wrong one. Not solved: code of dependencies below `.lake/packages`, and folders without Git.
- **Problems that agents logged, after 1.2.0.** A partial clone of Git, which lacks the contents of some files, was refused with "the Git checkout moved or changed" or as a damaged cache. freeCG now indexes what is there. When a commit is looked at without a checkout, it says how many files are missing, and the team server refuses such a clone. `freecg_explore` now says which of the named symbols have no definition in the index, and when a named file is left out because of its folder, such as `build`. Not solved: a question in plain words can still bring back unrelated code.

## Codex and Mistral Vibe

- **Shorter answers for Codex, 3.0.1** ([#173](https://github.com/getfreecg/freeCG/issues/173)). New text costs Codex 20 times more than text it reads again, and freeCG gave it more new text than it needs. It now gets at most 11,000 characters of source instead of 25,000, and the first line asks it to answer rather than check line numbers. In these answers functions that a question names and those that the shown code calls come before others, and long code is cut into parts of 12 lines instead of 24. Cost against no freeCG at low effort, two runs per question:

  | | 3.0.0 | Shorter | Shorter, named and called functions first |
  | --- | ---: | ---: | ---: |
  | Sol, eight questions not used for this | +3% | -1% | **-9%** |
  | Astra, the same | +6% | -1% | **-10%** |
  | Sol, the ten known questions | -1% | -4% | **-13%** |
  | Astra, the same | +22% | +3% | +4% |

  The known questions chose the settings, and 3.0.0 has four runs on each of them. The answers named about as many of the expected parts. 7,000 characters were worse for Sol (+2%), and 38,000 for both (+10% and +35%). Other agents get the same source as before: 100 answers each for Claude and Mistral are equal but for the version. With the new order and parts Mistral saved 37% on the ten questions instead of 40%, and on VS Code and Excalidraw it opened the files itself in 5 of 8 runs instead of 1. [Raw data](../baseline/final/codex-3.0.1.json.gz).
- **A long list of callers says how many there are, 3.0.1** ([#177](https://github.com/getfreecg/freeCG/issues/177)). With more than 100 callers `freecg_explore` listed 100 and called them all. Now every caller is named, those over the limit without their code, or the answer says how many are missing. `freecg_callers` and `freecg_callees` say it too.
- **Codex and Vibe by price, 27 December 2026.** Neither reports a cost, so we had compared all their tokens. Most of those are read again from the cache, where they cost 8 to 20 times less. By list price (`python baseline/agent-bench/price.py`) the savings of Mistral hold, at 33 to 57%. Those of Codex do not, except for finding callers: on other questions Sol costs 7% less to 2% more with freeCG and Astra 19 to 30% more. The figures for Codex and Vibe further below count tokens. Also tried since 3.0 on the same ten questions, two runs each: answers of up to 38,000 characters for Codex. They held 48% of the lines that agents cite and not 40%, but raised the cost against no freeCG from -4% to +4% for Sol and from +17% to +27% for Astra (with output at six times the price of input).
- **Who calls this, 3.0.** A question for the callers of one symbol now gets all of them from `freecg_explore`, with the code of each call and no other source: 1,100 to 5,100 characters. Before, it got about 22,000 characters of source and a list that stopped after four files, and the agents searched again. Agents had to list all callers of functions in TypeORM and VS Code that a script picked at random, with the TypeScript compiler as the judge. Mean tokens per question against no freeCG, at low effort:

  | | Before (8 functions, 2 runs each) | After (7 other functions, 1 run each) |
  | --- | ---: | ---: |
  | Codex, GPT-6.3 Astra | +30% | -15% |
  | Codex, GPT-6.2 Sol | +40% | -25% |
  | Mistral 5 Flash | +42% | +172%, median -19% |

  All named 97 to 100% of the callers, with freeCG and without. One run of Mistral took 1.5 million tokens, because it wrote a checker of its own. Claude Opus 5.6 cost 36% less already before.
- **What a change reaches, 3.0.** The same list answers "what breaks if I change X", "what is affected" and "rename X", followed by the source of X. For two functions of this repository, asked in three ways, all 5 of 5 callers are named, before 1 to 3, in about 4,600 characters instead of 22,500. Not measured with agents.
- **Codex**, 2.5.0. On three questions about code that the model does not know, Codex Sol at low effort needed 86,835 tokens instead of 110,004 (-21%, four runs each) and 4.1 calls instead of 5.3. 2.4.0 saved nothing there. On raft and scrapy, which it knows by heart, it is still 3% more. Codex now reads how to call the tool, and answers to questions show the parts of files that fit best: 32% of the places that real fixes changed, before 25%, on 151 questions not used for tuning. Worse: 3 points less recall of files. [Details](agent-tests.md#what-we-fixed-to-get-here)
- **Codex and Mistral Vibe**, 2.2.0. The [agent benchmark](../baseline/agent-bench/run.py) can ask both. Codex 0.180 shows a model only the first line of the server's instructions, and Vibe 3.2 only its name, so neither used freeCG much without a rule. The first line now says what to do. Vibe cuts tool answers over 4,000 tokens to 2,000, so it gets shorter ones. In small trials at low effort, on the four raft and scrapy questions of `tuning.json`:

  | Mean per question | Runs | Tokens | Calls | Seconds | Parts named |
  | --- | ---: | ---: | ---: | ---: | ---: |
  | Mistral 5 Flash, no freeCG | 12 | 289,617 | 9.6 | 43.8 | 0.60 |
  | Mistral 5 Flash, 2.1.0 | 12 | 272,271 | 12.4 | 38.3 | 0.56 |
  | Mistral 5 Flash, 2.2.0 | 12 | 147,452 | 6.8 | 22.6 | 0.75 |
  | GPT-6.2 Sol, no freeCG | 8 | 88,091 | 4.9 | 27.8 | 0.55 |
  | GPT-6.2 Sol, 2.2.0 | 8 | 81,142 | 2.8 | 26.6 | 0.60 |

  For Codex this is no saving yet. It used 8% fewer tokens in all, only because of one question. On the other three it used more, and the mean change per question is +33% (+65% in an earlier trial with one run each). Tokens that were not cached rose by 56%. Limits of 13,000 and 8,000 characters led to more calls and more tokens than 25,000. The full benchmark with the held-out questions is still to do.

## Languages and kinds of files

- **Rust items inside of macros, 3.0.0.** Rust projects often wrap whole functions in a macro that switches them on, such as `cfg_rt! { pub fn spawn() {} }`. freeCG skipped them, so `tokio::spawn` was missing, and links that go through such modules too. They are now read if the macro holds nothing but items. The judge is rust-analyzer with all features, and `score.py` counts:

  | | Real links found | Links that are correct |
  | --- | ---: | ---: |
  | Tokio (5b726c6) | 36.6% to **79.0%** | 99.70% to **99.78%** |
  | tokio-util | 53.9% to **89.2%** | **99.80%** to 99.73% |
  | tokio-postgres | 95.8% to **98.0%** | 100% to 100% |
  | tinyvec | 88.5% to **92.6%** | 100% to 100% |

  Of the 38 crates in the accuracy test, 7 got more links and none lost one. Tokio was never in that test, which is why the gap went unseen.
- **Answers that left out what was asked for, 3.0.0.** Found by looking at why agents spent more on Tokio with freeCG. A named function was cut although there was room for it. In `multi_thread worker.rs` the folder was looked up as a function. The note about the lines that are left of a long file was cut off. A question how something works now starts with the explanation at the top of a file, if a long one fits the question. The 98 questions of the search test find as much as before.
- **Tighter answers, 3.0.0.** Replaying the questions that agents asked showed where the tokens went. A line number stood on every line and took a sixth of them, now it stands on every tenth. A class that was named showed only its head although the answer had room. The rest of the room went to short methods that nobody asked for, and a long one that fits the question was never shown. `task harness` in a question is now taken for `task/harness.rs`. Gaps name the functions that fit the question first. Tried and dropped: a shorter list of further files at the end. Codex (Sol) then needed a third call in all four runs.
- **A line for Mistral Vibe that gives the exact call, 3.0.0.** Vibe shows the model only the name of the server. Each run spent two steps on looking up the tool, and when several calls ran in one script, Vibe cut the result and the model fetched the same text again in parts. A line with the call itself, and the advice to make one call per script, changed Mistral from 40% more tokens than without freeCG to 50% fewer on the seven famous questions, and from -51% to -71% on the three new ones (4 runs each, same program). Tried with the same line and dropped: a list of files and symbols instead of code. It needed 2 to 25 calls instead of 1 to 5, and used more tokens on seven of ten questions ([all results](agent-tests.md)).
- **Lean 4** has its own scanner, because its syntax is not fixed. On projects not looked at before, 99.2% of its links were correct and 88% were found, from 67% to 92% per project ([accuracy](../baseline/accuracy/README.md#lean)). It is below the 90% of the other languages.
- **Open namespaces of Lean, after 2.0.0.** Each scope had its own copy of all namespaces that are open there. Equal lists are now kept once. It matters in projects with many scopes and long `open` lines. Where each short file opens 200 namespaces (`large_project.py make DIR --files 40000 --opens 200`), peak memory of three runs went from 2.35-2.39 to 2.26-2.30 GB, at the same speed. Mathlib and the invented project without such lines gain nothing. All three graphs are the same.
- **Emacs Lisp** is in from v64 on, with a reader of its own. Emacs judges it. Two projects were scored once and not used for a fix: 99.71% of their links are correct and 97.4% are found. All five projects have 99.84% and 89.2%, below the goal of 90%. The missed links of dash are the cause: they are in one file of examples, inside a macro that does not say if its arguments are code. The other four have 98.5% found ([accuracy](../baseline/accuracy/README.md#emacs-lisp)). In 42 projects all nodes and links of other languages are the same as before. What got worse: the program is 0.28 MB larger (109.89 to 110.17 MB, all features), and a repository with Emacs Lisp takes the time and memory to read it. Medians of 5 alternating rounds of `freecg index --cache EMPTY --repo REPO` on 6 threads of a Windows PC in use:

  | | Before | After |
  | --- | --- | --- |
  | lsp-mode, 183 Emacs Lisp files | 0.47 s, 60 MiB, none of them read | 0.51 s, 88 MiB |
  | Magit, 49 Emacs Lisp files | 0.28 s, 21 MiB, none of them read | 0.32 s, 49 MiB |
  | TypeORM, no Emacs Lisp | 2.57 s, 264 MiB | 2.54 s, 264 MiB |
- **Builds of Maven and Gradle** are in from v64 on: modules and what they need, tasks, version catalogs, convention plugins and properties. The tools themselves judge them. On five projects of Maven, 99.66% of the links are correct and 96.34% are found. On three of Gradle it is 100% and 99.13%, without dependencies that a loop over modules adds (85.22% with them). The three projects scored once have 100% correct and 96.8% to 100% found. Flink was held out at first and missed the goal of 99% correct with 98.65%. It led to the rule for properties in Maven profiles and now has 99.46% ([results and commands](../baseline/accuracy/README.md#builds-of-maven-and-gradle)).
  - What got worse: the program grew by 0.39 MB. In Flink 92.9% of the links are found and not 94.7%, since the rule leaves out a property if a profile could change it. Medians of five runs of `freecg index --cache EMPTY --repo REPO`, before and after: Flink 28.16 s and 27.74 s, 2,744 MiB and 2,749 MiB. TypeORM 2.43 s and 2.42 s, 263 MiB and 265 MiB. dubbo 4.09 s and 4.08 s, 530 MiB and 529 MiB, and its graph grew from 78.55 MB to 78.84 MB.
  - All rows outside of the new nodes and links are the same as before in 127 of 127 projects.
- **Notebooks, HTML and CSS** are in from v63 on. The Python of a Jupyter notebook goes through the Python extractor, with lines of the `.ipynb` file. On five projects 99.98% of its links are correct and 99.5% are found. For pages and style sheets of six projects 99.96% are correct and 99.2% are found. ArchiveBox, not looked at before and scored once, has 99.88% and 99.2%. A name that several loaded sheets declare has a link to each ([results and commands](../baseline/accuracy/README.md#notebooks-and-pages)).
  - What got worse: the program grew by 0.30 MB. Projects with pages or notebooks take more time and space. Medians of five runs of `freecg index --cache EMPTY --repo REPO`, before and after: TypeORM 2.43 s and 2.45 s, 27.77 MB and 27.84 MB. picocli with 699 pages of documentation 1.65 s and 1.81 s, 16.51 MB and 17.02 MB. healthchecks 0.79 s and 0.88 s, 5.50 MB and 6.55 MB. pytudes with 124 notebooks 0.38 s and 0.92 s, 0.50 MB and 4.07 MB, and memory from 51 to 168 MiB.
  - All rows outside these formats are the same as before in 173 of 174 projects. In pugixml only the end column of 11 XML files in UTF-16 and UTF-32 differs, which now count as binary. Names of a notebook are no rivals for those of a module.
  - A binary file, such as an MPEG video named `.ts`, is no longer parsed and keeps only its file node. The index did not finish on one of 1 MB before.
- **Types from library jars** for Java, Kotlin and Scala are in from v70 on (#47). If a build has downloaded the jars that the build files name, freeCG reads the signatures in them, so a call on the result of a library method can lead to code of the project. It downloads and runs nothing, and a library gets no nodes ([how](../rust/extraction/README.md#library-jars)). Kotlin goes from 96.98% to 98.94% found, Java from 98.66% to 98.71%, and Scala stays at 96.05%. Correct is the same or 0.01 points higher. Of three projects scored once, ktlint goes from 97.44% to 99.42%, jimfs from 97.43% to 99.71%, and clikt stays at 98.88% ([results and commands](../baseline/accuracy/README.md#library-jars-for-java-kotlin-and-scala)).
  - Two machines with different jars can have different links. The graph of a commit and the team server use no jars, so they are the same everywhere. A jar that a build has just downloaded can take 10 seconds to count.
  - Not read: jars that only another library needs, unless a lock file names them, and versions that a program works out.
  - What got worse: a checkout with jars takes more time and memory. The program grew by 0.39 MB. One right link in detekt is gone. In 107 of 107 projects of other languages all rows are the same as before. Medians of 5 rounds of `freecg index --cache EMPTY --repo REPO` and `freecg search main`, on 6 threads of a Windows PC in use:

  | | Before | After, no jars | After, with jars |
  | --- | ---: | ---: | ---: |
  | detekt, first index | 1.40 s, 224 MiB | 1.41 s, 225 MiB | 2.14 s, 332 MiB |
  | detekt, index when the 41 jars are known | | | 1.59 s, 314 MiB |
  | detekt, answer of a new process | 0.19 s, 24 MiB | 0.19 s, 29 MiB | 0.26 s, 31 MiB |
  | detekt, answer after an edit | 0.55 s, 184 MiB | 0.58 s, 188 MiB | 0.79 s, 272 MiB |
  | VS Code, first index | 52.2 s, 2,532 MiB | 51.9 s, 2,506 MiB | |
  | VS Code, answer after an edit | 9.04 s, 3,531 MiB | 8.40 s, 3,504 MiB | |
  | TypeORM, first index | 2.42 s, 266 MiB | 2.46 s, 264 MiB | |
  | TypeORM, answer after an edit | 0.71 s, 220 MiB | 0.71 s, 225 MiB | |

  After 40 random edits each, the graphs of detekt and okhttp with jars, and of detekt and TypeORM without, are equal to a new index (`python baseline/differential.py EXE SCRATCH --steps 40 --jobs 2 REPO`).
  What was read from the 41 jars of detekt is kept in the cache and takes 4.5 MB.
- **CUDA and Metal**, 2.4.0. SpannerCG reads `.cu`, `.cuh` and `.metal` files as C++, and the Rust port had lost them. What only these languages have, such as `__global__`, `<<<1, 256>>>` and `[[buffer(0)]]`, is now hidden from the C++ parser ([`dialect.rs`](../rust/extraction/src/resolve/ccpp/dialect.rs)). In llm.c all 156 lines that start a kernel link to it, and all 9 Metal files of MetalPetal are read without errors. 28 random links from both, read by hand, were right. No compiler has judged them.
- **`class_alias` in PHP**, 2.4.0. A new name without a namespace, as in `class_alias(Base::class, 'Old')`, was ignored.
- **Lean as Lean writes it**, from v67 on (#66). The MCP tools show `theorem`, `lemma`, `axiom` and other words instead of `function`, and `Demo.double` instead of `Demo::double`. The JSON of `freecg search`, `node`, `callers` and `callees` has them as `declaration` and `full_name`, next to the old fields. The written type of a `def` is its `return_type`.
- **Source in folders that look like build output** is in from v65 on. freeCG left out every folder named `build`, `dist`, `out`, `target`, `obj`, `vendor` or `coverage`, in any case. The Perl project Dist::Zilla lost 166 of 223 files by it, all in `lib/Dist`. Tools write these names in lower case and next to the project, so `Dist` and `Build` are now read, and `build`, `out` and `target` below `src`. A `.gitignore` still decides. This differs from the TypeScript reference.
- **Perl** is in from v65 on, with a parser of its own. Perl itself is the judge: a module notes what each name is bound to while the tests run. On eight projects 99.73% of the links are correct and 91.3% are found. **Catalyst, held out and scored once, misses the goal with 98.91% and 58.3%** ([accuracy](../baseline/accuracy/README.md#perl)). Open are the class of the context `$c` that Catalyst hands to each action, and a parent that `import` adds while it runs. `local *name = sub` was taken for a declaration. Since that was fixed, after the score, Catalyst has 99.59% and 59.0%. Dist::Zilla, held out before, first gave 100% and 29%. With its folders, the groups of `Sub::Exporter` and `my $self` in a constructor of any name, read since v66, it has 99.74% and 91.2%. If the class of a value is not written, the methods called on it decide, but only with enough evidence. That costs 0.5 to 2.7 points of found per project. In 127 projects of other languages all rows are the same as before (each indexed with the old and the new program). The random edits of `python baseline/differential.py EXE SCRATCH --steps 40 --jobs 2 dancer2 Dist-Zilla` gave the same graphs as a new index. v66 has the same speed and memory as v65 (ExifTool 0.60 s after 0.61 s, TypeORM 2.53 s after 2.51 s). What got worse with Perl in v65: the program is 0.3 MB larger (109.9 to 110.2 MB, all features), and a repository with Perl takes the time to read it. Medians of 5 alternating rounds of `freecg index` on 6 threads of a Windows PC in use:

  | | Before | After |
  | --- | --- | --- |
  | ExifTool, 362 Perl files | 0.37 s, 72 MiB, none of them read | 0.59 s, 148 MiB |
  | TypeORM, no Perl | 2.48 s, 264 MiB | 2.48 s, 262 MiB |
- **PowerShell, Bash and HCL** are in from v62 on. PowerShell itself judges its scripts, and a trace of the tests judges Bash. On five projects each, 99.99% of the links are correct and 99.4% are found for PowerShell, 99.46% and 97.5% for Bash. The project of each that was never used for a fix has 100% and 100%, 100% and 99.8%. The trace sees only code that ran: a third of the Bash links are judged ([accuracy](../baseline/accuracy/README.md#powershell-and-bash)). HCL was only read by hand, 42 links, all right. In 164 projects all nodes and links of other languages are the same as before. What got worse: the program is 1.7 MB larger (107.8 to 109.5 MB, all features), and a repository with scripts takes the time to read them. Files without an extension are opened to read their first line. Medians of 9 alternating rounds of `freecg index` on 6 threads of a Windows PC in use:

  | | Before | After |
  | --- | --- | --- |
  | dbatools, 1,838 PowerShell files | 0.51 s, 76 MiB, no graph | 0.69 s, 128 MiB |
  | TypeORM, no PowerShell | 2.70 s, 262 MiB | 2.60 s, 261 MiB |
- **Lua and Luau** have a parser and resolver of their own from v60 on. Language servers judge them. On nine projects 99.8% of the links are correct and 95.9% are found for Lua, 99.6% and 99.1% for Luau. The four projects that were not used for fixes have 99.6% and 96.9% for Lua, 99.0% and 98.3% for Luau. Three other held-out projects missed the goal at first, showed three causes and no longer count as held out ([accuracy](../baseline/accuracy/README.md#lua-and-luau)). In 148 projects of other languages all links are the same as before. In two C projects with Lua files, 61 links have a higher confidence, because names in Lua no longer compete with them. The random edits of `python baseline/differential.py EXE SCRATCH --steps 40 --jobs 3 lazy.nvim lute` gave the same graphs as a new index. What got worse: the program is 0.4 MB larger (103.2 to 103.5 MB), and Lua projects need more memory. Medians of 5 alternating rounds of `freecg index` on 6 threads of a Windows PC in use:

  | | Before | After |
  | --- | --- | --- |
  | KOReader, Lua, 230,000 lines | 1.26 s, 152 MiB | 1.32 s, 281 MiB |
  | Lute, Luau | 0.87 s, 119 MiB | 0.77 s, 147 MiB |
  | TypeORM, no Lua | 3.00 s, 267 MiB | 2.94 s, 269 MiB |
- **Elixir** is in from v59 on, with the grammar of the Elixir team. The compiler judges it. On three projects not looked at before, the first build had 99.96% of the links correct and 98.5% found. On the two it was built with, it has 99.88% and 99.6% ([accuracy](../baseline/accuracy/README.md#elixir)). The graphs of 148 projects in other languages are the same as before, row by row. What got worse: the program is 1.6 MB larger (101.5 to 103.2 MB, all features), and a repository with Elixir now takes the time to read it. Medians of 9 alternating rounds of `freecg index` on 6 threads of a Windows PC in use:

  | | Before | After |
  | --- | --- | --- |
  | TypeORM, no Elixir | 2.66 s, 259 MiB | 2.63 s, 260 MiB |
  | Hexpm, 1,122 Elixir files | 0.32 s, 39 MiB, none of them read | 1.00 s, 121 MiB |
- **Haskell** is in from v61 on, with tree-sitter-haskell v0.23.1. GHC judges it. On three projects not looked at before, the first build had 99.18% of the links correct and 98.6% found. One of them, megaparsec, has 98.47% correct, mostly because the rule takes a constructor for the type of the same name. On the two it was built with, one link of 28,300 is wrong and 98.7% are found ([accuracy and commands](../baseline/accuracy/README.md#haskell)). The graphs of 148 projects in other languages are the same as before, row by row. What got worse: the program is 4.2 MB larger (103.2 to 107.4 MB), and a repository with Haskell now takes the time to read it. Medians of 9 alternating rounds of `freecg index` on 6 threads of a Windows PC in use:

  | | Before | After |
  | --- | --- | --- |
  | TypeORM, no Haskell | 2.86 s, 260 MiB | 2.85 s, 260 MiB |
  | aeson, 130 Haskell files | 0.22 s, 17 MiB, none of them read | 0.43 s, 58 MiB |
  | Shake, 135 Haskell files | 0.40 s, 48 MiB, none of them read | 0.52 s, 70 MiB |

  `python baseline/differential.py EXE SCRATCH --steps 40 --jobs 2 REPO...` gave the graph of a fresh index on Shake, ShellCheck and click. aeson passes only without its two symlinked `.hs` files. Git for Windows writes such links as text, and then an updated index has them and a fresh one does not. A Python project with a symlink fails in the same way, so this is not from Haskell. It is not fixed yet.
- **SQL** has its own scanner too, for the dialects of six databases. PostgreSQL and SQLite judge it. On four projects not looked at before, the first build had 98.54% of the links correct and 92.23% found, now it is 99.36% and 98.22% ([accuracy](../baseline/accuracy/README.md#sql)).
- **Terraform** matched [250 nodes and 805 edges across 11 pinned files](../baseline/tf-source.json). [Module edits and rollback](../baseline/terraform.json) passed.
- **Lean projects that were built.** freeCG reads the `.ilean` files that the compiler left in `.lake/build` and adds the links that only elaboration finds ([how](../rust/extraction/README.md#lean)). A file that was edited since does without until the next build. The published accuracy is without a build. With one the same files are source and judge, so a score says nothing. With 86 of 295 modules of two projects edited after the build, none of the 16,121 links from the old build was missing from the graph of a new one. In 120 random edits of those projects the short way for large projects gave the graph of the full one. Without a build the graphs of 136 projects are the same as before, row by row. Single runs on a Windows PC in use:

  | | Mathlib, before | Mathlib, built | 113,136 files (12 Mathlibs), before | The same, built |
  | --- | --- | --- | --- | --- |
  | Index | 9.5 s | 10.6 s | 130 s | 140 s |
  | Peak memory of an index | 0.76 GB | 0.78 GB | 4.5 GB | 4.6 GB |
  | First question of a server | 1.2 s | 1.3 s | 7.1 s | 9.3 s |
  | First edit in a server | 3.1 s | 2.0 s | 18.8 s | 19.9 s |
  | Peak memory of that edit | 0.72 GB | 0.74 GB | 6.4 GB | 6.5 GB |
  | Links | 2.17 million | 2.36 million | 25.2 million | 27.4 million |

  The first index after a build is a new baseline. The view of a commit has no compiler links, so in a built project it needs another one.

## Crashes and other bugs

- **Since 1.1** three causes of trouble are gone. An index that took longer than the time limit of an agent was thrown away and started again with each question: now it goes on, and the answer says so after 45 s (#62). An MPEG video named `.ts` kept an index busy without end. Symlinks that Git wrote as text files on Windows came into the index after an edit, as files that hold only a path (#60). `freecg hooks install` lets Git start an index (#63), and the columns of a SQL schema no longer hide code in `freecg_explore` (#64).
- **Crash on variables in a circle, up to 1.2.0.** `var A = B` and `var B = A` at the top of a Go, Swift or Dart file overflowed the stack and ended the index of the whole project. Go has this in 1.1.0 too. Similar circles in 27 other kinds of files did no harm.
- **A file that goes while it is read, up to 2.0.0,** ended a question with `sync: No such file or directory`. freeCG now looks at the checkout again.
- **C# delegates that take themselves, 2.0.2.** With `delegate int Step(int at, Step next);` freeCG looked for type arguments in the delegate, found it there again and ended with a stack overflow, also in 2.0.1. It stopped the index of the .NET runtime. That now takes 90 s for 46,312 indexed files (6 threads at idle priority of a PC in use, one run). An edit there takes 16 s, 12 s of it to link C#.
- **Memory error in grammars, found before 1.2.0.** The trial build for ARM Linux stopped while it indexed this repository. The scanners of tree-sitter grammars grow lists through a pointer of another type, which lets GCC and Clang go on with an old address. All grammars are now compiled with `-fno-strict-aliasing` ([config](../.cargo/config.toml)). On GitHub's ARM machine every run of the old build failed, and 6 of 6 runs with the option passed. Valgrind named the place: `advance` in the Haskell scanner, where a character is added to a list that has moved. The grammars of Python, Ruby and C# have the same code, also in 1.1.0, where no failure is known.
- **Windows that flashed up** on Windows, from 1.2.0 on: with `freecg hooks install`, each index after a Git operation opened a terminal window for every call of `git`. It now runs hidden.
- **Extremely deep nesting** no longer ends the index (#70). A file with more than 10,000 levels of brackets, calls in a chain, `else if` or type arguments overflowed the stack. Its text is now checked before it is parsed, and the file is listed as incomplete. All 58 kinds of nesting that were tried work with 12,000 levels.

## Early work on the port

- **Extraction** matched [218/218 pinned files](../baseline/source-parity.json) natively. Restart parsed zero files.
- **Coverage** includes 53 languages in the [inventory](../rust/extraction/coverage/coverage.json). All inventory samples ran natively. Elixir, Haskell, Lean, SQL, HCL, PowerShell, Bash, Perl, HTML, CSS, Emacs Lisp and Gradle are not in the reference. Across the full suite 206 matched natively and 15 matched through fallback.
- **Typed map cost** split [12 paired runs](../baseline/syntax-v34-scoped.json) evenly against 139acaa. Median extraction was 570.5 ms versus 569.4 ms.
- **Local verification** passed 340 workspace tests, 22 kernel tests and both SQLite fixture sets.
- **Early graph comparison.** All 5,395 nodes matched, and Rust left out 1,586 [reference edges](../baseline/source-graph.json). Their breakdown is under [verified differences](port.md#verified-differences). Later work compares with compilers, see below.

## Releases

- **[1.1.0](https://github.com/getfreecg/freeCG/releases/tag/v1.1.0)** was released on that day. With its published archives the local [drills](../baseline/drills/README.md) pass on Windows and Linux: install, upgrade from 1.0.0, rollback, damage, restore and migration. The team server drills were not repeated.
- **[1.2.0](https://github.com/getfreecg/freeCG/releases/tag/v1.2.0)** was released on 24 December 2026. With its published archives the same local drills pass on Windows and Linux, upgraded from 1.1.0. The team server drills were not repeated.
- **[1.2.1](https://github.com/getfreecg/freeCG/releases/tag/v1.2.1)** and **[1.2.2](https://github.com/getfreecg/freeCG/releases/tag/v1.2.2)** followed on the same day with fixes: a crash on variables that stand for each other, partial clones, and terminal windows that flashed up on Windows. The same drills pass on Windows and Linux, upgraded from the version before.
- **[2.0.0](https://github.com/getfreecg/freeCG/releases/tag/v2.0.0)** was released on 24 December 2026. The same drills pass with its published archives on Windows and Linux, upgraded from 1.2.2. On macOS and ARM Linux GitHub installed it and indexed this repository, nothing more was tried there.
- **2.0.1** followed on 25 December 2026 with faster edits in large projects, a faster first index and fixes. [What changed](https://github.com/getfreecg/freeCG/releases/tag/v2.0.1). The same drills pass with its published archives on Windows and Linux, upgraded from 2.0.0. The damage drill first had to learn the new name of the stored parse results. On macOS and ARM Linux nothing was tried by hand.
- **2.0.2** followed on the same day with faster edits in large projects of most languages and a fix for a crash on C#. [What changed](https://github.com/getfreecg/freeCG/releases/tag/v2.0.2). The same drills pass with its published archives on Windows and Linux, upgraded from 2.0.1. On macOS and ARM Linux nothing was tried by hand.
- **2.0.3** followed on 26 December 2026. It starts faster in large projects and needs less memory for the first index of Lean. [What changed](https://github.com/getfreecg/freeCG/releases/tag/v2.0.3). The same drills pass with its published archives on Windows and Linux, upgraded from 2.0.2. On macOS and ARM Linux nothing was tried by hand.
- **2.1.0** followed on the same day. It finds the files of a question more often, also from earlier commits, and says what it knows about named files that are not indexed. [What changed](https://github.com/getfreecg/freeCG/releases/tag/v2.1.0). The same drills pass with its published archives on Windows and Linux, upgraded from 2.0.3. On macOS and ARM Linux nothing was tried by hand.
- **2.2.0** followed on the same day. Codex uses it without a rule, Mistral Vibe gets answers that it passes on whole, and large projects are updated faster after an edit that only adds code. [What changed](https://github.com/getfreecg/freeCG/releases/tag/v2.2.0). The same drills pass with its published archives on Windows and Linux, upgraded from 2.1.0. On macOS and ARM Linux nothing was tried by hand.
- **2.3.0** followed on the same day. Large projects are updated faster after an edit that changes or removes code or comments. [What changed](https://github.com/getfreecg/freeCG/releases/tag/v2.3.0). The same drills pass with its published archives on Windows and Linux, upgraded from 2.2.0. On macOS and ARM Linux nothing was tried by hand.
- **2.4.0** followed on the same day. It reads CUDA and Metal, shows matching code outside of functions, and updates large PHP projects faster. [What changed](https://github.com/getfreecg/freeCG/releases/tag/v2.4.0). The same drills pass with its published archives on Windows and Linux, upgraded from 2.3.0. On macOS and ARM Linux nothing was tried by hand.
- **2.5.0** followed on 2026-12-27. Answers show more of the lines that matter, and agents can take their first index from the team server. [What changed](https://github.com/getfreecg/freeCG/releases/tag/v2.5.0). The same drills passed from 2.4.0 to 2.5.0 and back, on Windows and Linux.
- **3.0.0** followed on 2026-12-27. Agents get what they need in one call more often, and more of Rust is read. [What changed](https://github.com/getfreecg/freeCG/releases/tag/v3.0.0). The same drills passed from 2.5.0 to 3.0.0 and back, on Windows and Linux.
- **3.0.1** followed on 2026-12-28. Long lists of callers are complete or say what is missing, and Codex gets shorter answers. [What changed](https://github.com/getfreecg/freeCG/releases/tag/v3.0.1). The same drills passed from 3.0.0 to 3.0.1 and back, on Windows and Linux.
- **3.0.2** followed on the same day. `freecg rollback` without an earlier graph says so instead of showing a database error. [What changed](https://github.com/getfreecg/freeCG/releases/tag/v3.0.2). The same drills passed from 3.0.1 to 3.0.2 and back, on Windows and Linux.
- **3.1.0** followed on 2026-12-29. `freecg setup vibe` adds freeCG and its line of instructions to Mistral Vibe. [What changed](https://github.com/getfreecg/freeCG/releases/tag/v3.1.0). The same drills passed from 3.0.2 to 3.1.0 and back, on Windows and Linux.
- **3.2.0** followed on 2026-12-30. Large projects in Java, C#, Dart, C and C++ need 14 to 32% less memory for the first index, and an agent can ask a team server about a project without a clone. [What changed](https://github.com/getfreecg/freeCG/releases/tag/v3.2.0). The same drills passed from 3.1.0 to 3.2.0 and back, on Windows and Linux.

## The decision for 1.0

The owner approved 1.0 on 22 December 2026, once Lean 4 was included and measured. This was the report. "The table" in it is the one of that day.

### Was it ready?

| Condition for 1.0 | State |
| --- | --- |
| More correct and more found than SpannerCG and CodeGraph in every measured language | Met over all projects of each language |
| Over 90% found and correct in every language | Met over all projects. On held-out projects alone, Ruby (89.8%), C++ (88.2%) and Kotlin (87.5%) miss it |
| A commit does not write a new index | Met: 0.1 to 0.2 MB for a one-file commit in TypeORM, before 242 MB |
| The same on the team server | Met: about 2 MB for a one-file commit in TypeORM, before 482 MB |
| Install, upgrade, rollback, backup and restore work | Met on Windows and Linux, see [drills](../baseline/drills/README.md) |
| Speed, memory and CSR on a quiet machine | Done, see below |
| Agent benchmark against no tool, SpannerCG and CodeGraph | Done, freeCG has the best average in time, cost, tokens and calls |

Ready for 1.0, with one choice for the owner. The three held-out results below 90% are the only condition that is not met in its strictest reading. In each of the 137 projects on its own, freeCG still finds more links than both other tools, and neither has a higher share of correct ones. The lowest are kramdown (Ruby, 75.7% found), yaml-cpp (82.4%) and snappy (84.0%, both C++). Waiting for these would delay a version that is already ahead.

### What 1.1 changed

Work for 1.1 on 23 December 2026 changed these points, measured with commit 272e8c6 where nothing else is said:

- **Over 90% found on held-out projects** is now met in the 14 languages that have such projects in the scored set. Lowest are Ruby (92.4%), Scala (92.9%) and Go (94.1%). C++ has 97.9% and Kotlin 99.3%. The TypeScript project there was read during this work, so it is no longer unseen. Two new ones gave 89.5% (Verdaccio) and 94.8% (Vite) at first sight.
- **Lean stays below 90%**: 88.7% over nine projects, 88.3% without the tuned ones. The rest needs Lean's own elaboration. If the project was built with Lake, freeCG now reads what the compiler found. The same files are then source and judge, so there is no accuracy figure for that. With a build that was out of date, none of 16,121 links was missing from a new one.
- **Very large repositories:** the project that did not finish in 1.0 now takes 4 minutes and 14 GB. In projects where thousands of classes share method names, linking no longer takes quadratic time.
- **VS Code** takes 26.8 s to index and 1.0 GB of disk, where 1.0 takes 48.1 s and 1.9 GB on the same quiet PC. An answer after an edit takes 2.4 s, before 2.6 s, and the first one 4.0 s, before 6.1 s. Such an edit needs more memory at its peak: 3.64 GB, before 3.12 GB.

### Acceptance of the open goals

| Goal | Test | Result |
| --- | --- | --- |
| 10 Extraction | No unexplained difference from the reference | Met: 25 comparisons pass, each accepted difference has a reason. This is not an identical graph: compilers show many links of the reference to be wrong, so freeCG leaves those out |
| 11 CLI and MCP | Local indexing and queries on Windows and Linux without Node, SDK or database server | Met, by drills with the release archives |
| 12 Release | Commands, raw data, correctness, throughput, errors, latency, memory, disk | Met by this report. All figures are measurements, none are projections |

### Correctness

- [Accuracy](../baseline/accuracy/README.md) compares links with a compiler or type checker in 137 projects and 16 languages. The page lists every result and the links that could not be judged. CodeGraph is slightly ahead on correct links in PHP when the exact line counts.
- An edit, commit, branch switch or restart gives the same graph as a new index. 3,840 random steps and 49 steps of this repository's history were compared.
- 25 comparisons with the TypeScript reference and the PostgreSQL suite pass. Each accepted difference has a written reason.

### Lean 4, and the build of 1.0

Lean 4 was added after the measurements above. On 22 December 2026 the build with Lean was scored again, on a PC in use:

- All 137 projects give the same counts of confirmed, wrong and found links as before. The change to Lean did not touch other languages.
- On Lean projects that had not been looked at before, 99.2% of the links were correct and 88% were found, from 67% (lean4lean) to 92% (CSLib). That is below the 90% of the other languages. freeCG leaves out names that only Lean's own elaborator can resolve. [All ten measurements](../baseline/accuracy/README.md#lean).
- Neither SpannerCG nor CodeGraph 1.6.7 indexes Lean.
- An index takes as long as in 0.3.0-beta.2. Medians of 7 alternating rounds: TypeORM 3.6 s and 3.9 s in the beta, OkHttp 2.0 s in both, Rich 0.52 s in both, Spectre.Console 1.1 s in both.

| Index of | Lean files | Time, 3 rounds | Index on disk |
| --- | ---: | ---: | ---: |
| Mathlib | 9,428 | 26 to 30 s | 326 MB |
| Lean itself | 2,890 | 8 to 10 s | 113 MB |
| Verso | 799 | 1.3 to 1.9 s | 12 MB |
| Batteries | 297 | 0.7 to 1.0 s | 4 MB |

Mathlib peaked at 2.2 GB of memory on Linux.

### Limits of 1.0

- Links come from syntax, without a type checker. Names that only exist at run time have no link, and answers say where such calls are.
- 42 languages are indexed and 17 are measured. Most links to VB.NET fields and constants are left out. Resolving VB.NET by type made its index up to twice as slow (staxrip 0.67 s to 1.25 s, DiskImageTool 0.61 s to 1.10 s).
- Memory grows with the source. A repository with over 100,000 files and several gigabytes of source used 42 GB before its index was complete, and the run was stopped ([#37](https://github.com/getfreecg/freeCG/issues/37)).
- The team server of 1.0 has no TLS. Later versions have it. It has no user accounts beyond a token file.
- After a return to 0.2.0-beta.1, offline graphs need one `freecg refresh`.
- No macOS drill has run outside CI.
