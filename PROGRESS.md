# freeCG progress

The current state. [What was built and measured](docs/history.md) has the record, also of what went against freeCG.

**Released:** [3.1.0](https://github.com/getfreecg/freeCG/releases/tag/v3.1.0) on 29 December 2026. [All releases](docs/history.md#releases)

| Part | State |
| --- | --- |
| Languages | 53, read without another program ([inventory](rust/extraction/coverage/coverage.json)) |
| Correct links | At least 99.3% in each of the 29 rows [judged by a compiler or a similar tool](baseline/accuracy/README.md) |
| Links found | 90% or more in 27 of them. Lean 4 has 88.7% and Emacs Lisp 89.2% |
| Cost for agents | At low effort Claude pays 30 to 41% less and Mistral 33 to 57% less. Codex saves on finding callers, and since 3.0.1 9 to 10% on eight other questions ([tests](docs/agent-tests.md)) |
| Large projects | VS Code: first index in 20 s, an edit is in the answer after 1.3 s ([speed](docs/release-candidate.md#speed-and-size)) |
| Team server | Files or PostgreSQL, TLS, and the first index for agents on other machines ([guide](docs/team-server.md)) |
| Editors | `freecg lsp` works. The [VS Code extension](editors/vscode/README.md) is not in the Marketplace yet |
| Systems | Install, upgrade and rollback are tested on Windows and Linux with each release ([drills](baseline/drills/README.md)). macOS and ARM Linux are only tested on GitHub |

## Open

- Codex with Astra gains little when the code is spread over several files ([#173](https://github.com/getfreecg/freeCG/issues/173)).
- Go on with a first index after a stop, and link in parts to need less memory ([#91](https://github.com/getfreecg/freeCG/issues/91)).
- Questions about a published repository without a clone ([#154](https://github.com/getfreecg/freeCG/issues/154)).
- Faster search inside of `explore`, and search by meaning. In a test the second found at most 5 points more of the expected files.
- Edits in Ruby, Lua and Objective-C still link all files of a large project.
- Not tested: upgrades on macOS, and a team server between two machines.

The [plan for 3.0](https://github.com/getfreecg/freeCG/issues/81) says what was done, moved or dropped, and [all issues](https://github.com/getfreecg/freeCG/issues) has the rest.

## Where things are

**Home:** the repository moved from NotoriousPyro to [getfreecg/freeCG](https://github.com/getfreecg/freeCG) on 2026-12-23. Old addresses of the repository, pull requests, files, releases and Git redirect. Direct links to old issues do not. Releases up to 1.1.0 are signed for the old name, so `gh attestation verify` needs `--owner NotoriousPyro` for them.

**Website:** `site/` builds it from the Markdown files, and [getfreecg.github.io](https://github.com/getfreecg/getfreecg.github.io) publishes main every hour. The example on its first page comes from freeCG's own dashboard (`site/demo.mjs`).

**The port:** freeCG began as a port of SpannerCG. [Its twelve goals](docs/port.md) and the [differences that were checked](docs/port.md#verified-differences) are kept as a record.
