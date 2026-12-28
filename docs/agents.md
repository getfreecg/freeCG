# Connect freeCG to your agent

Any agent that speaks MCP over standard input and output can use freeCG. The command is `freecg mcp`. No account, key or server is needed, and freeCG changes an agent's settings only if you run `freecg setup vibe`.

## Let the agent do it

Paste this into your coding agent:

```text
Set up freeCG, a local code graph that you use through MCP.

1. Run `freecg --version`. If it is missing, ask me before you download anything.
   Then take the archive for this system from
   https://github.com/getfreecg/freeCG/releases, compare it with SHA256SUMS
   of the same release, stop if they differ, and put `freecg` on my PATH.
2. Run `freecg status` in a Git repository. It must print JSON.
3. Add an MCP server named "freecg" to your own settings: command `freecg`,
   argument `mcp`, transport stdio. The format for each agent is in
   https://github.com/getfreecg/freeCG/blob/main/docs/agents.md
   Show me the change before you save it and keep my other servers.
4. Ask me how you should use it: "freeCG first", "as needed" or "no rule",
   and whether that is for all my projects or only this one. Add the matching
   line from "How the agent should use it" on that page to the instructions
   file you read, such as AGENTS.md or CLAUDE.md. Show me the change first.
5. Ask me which of my clones should index by themselves after a commit, pull
   or switch of branch, and offer the one we are in. For each that I name, and
   no other, run `freecg index` and then `freecg hooks install` in it. This
   adds a few lines to its Git hooks. If it says that another tool manages
   the hooks, show me the message and change nothing.
6. Tell me to restart you if you need it. Afterwards call `freecg_status`
   and tell me how many files it indexed.
```

## Do it yourself

Claude Code, Codex, Gemini CLI and Antigravity can install the [plugin](../plugin/README.md), which includes the server. Otherwise add the server as below. If `freecg` is not on the PATH that your agent sees, write its full path as the command. Apps started from the desktop often have a shorter PATH than your shell.

| Agent | Where | Checked |
| --- | --- | --- |
| Claude Code | `claude mcp add --scope user freecg -- freecg mcp` | Used |
| Codex | `codex mcp add freecg -- freecg mcp`, or [TOML](#codex) in `~/.codex/config.toml` | Used, with the TOML entry |
| Mistral Vibe | `freecg setup vibe` after 3.0.2, or [by hand](#mistral-vibe) | Used |
| Cursor | [JSON](#cursor-and-gemini-cli) in `~/.cursor/mcp.json` | Not tried. Its page about MCP is gone |
| Gemini CLI | [JSON](#cursor-and-gemini-cli) in `~/.gemini/settings.json` | From its [documentation](https://geminicli.com/docs/reference/configuration/) |
| VS Code with Copilot | [JSON](#vs-code) in `~/.copilot/mcp-config.json` or `.mcp.json` | From its [documentation](https://code.visualstudio.com/docs/agents/reference/mcp-configuration) |
| OpenCode | [JSON](#opencode) in `opencode.json` or `opencode.jsonc` | From its [documentation](https://opencode.ai/docs/mcp-servers/) |
| Zed | [JSON](#zed) in `settings.json` | From its [documentation](https://zed.dev/docs/ai/mcp) |

"Used" means that the agent has answered questions with freeCG. The others follow the agent's documentation of December 2026 and were not tried. If one is wrong, please [open an issue](https://github.com/getfreecg/freeCG/issues).

### Codex

```toml
[mcp_servers.freecg]
command = "freecg"
args = ["mcp"]
startup_timeout_sec = 30
tool_timeout_sec = 300
```

Indexing starts when your agent starts the server, not at its first question. If that index is not ready yet, the first question in a large repository waits up to 45 seconds for the index. After that, or if the client gives up first, indexing goes on in the background and a later question gets the answer. As soon as all files are read, about half way through a first index, questions about a name already get the places where it is defined. Such an answer says that the rest is still missing.

### Mistral Vibe

Run this once on each machine, then restart Vibe. It comes with the first version after 3.0.2:

```sh
freecg setup vibe
```

It adds the server to `~/.vibe/config.toml` and one line to `~/.vibe/AGENTS.md`, or in the folder that `VIBE_HOME` names. A server named `freecg` and a line that are already there stay. Windows and WSL are two machines here, unless they share the files. To undo it, delete the marked line and the server.

By hand, or with an older version, add the server:

```toml
[[mcp_servers]]
name = "freecg"
transport = "stdio"
command = "freecg"
args = ["mcp"]
startup_timeout_sec = 30
tool_timeout_sec = 300
```

**Then add this line to your instructions file**, for example `~/.vibe/AGENTS.md`. Vibe 3.2 tells the model only the name of the server, so it hardly uses freeCG without it. The line gives the exact call, which saves two steps in every session. `mcp_freecg` in it is `mcp_` and the `name` from above.

```text
To find or read code, call freeCG before grep or opening files. Skip the tool search and call it with run_typescript: `async function main() { return await tools.mcp_freecg.freecg_explore({query: "..."}); }`. The query is a question or up to 24 names of symbols and files, all in one. Make one freeCG call per script, as Vibe cuts off longer results. Answer as soon as you can. Use text search for logs, data and anything that is not code.
```

With it, Mistral cost [33 to 57% less](agent-tests.md) than without freeCG.

### Cursor and Gemini CLI

```json
{"mcpServers": {"freecg": {"command": "freecg", "args": ["mcp"]}}}
```

### VS Code

For Copilot, in `~/.copilot/mcp-config.json` for all projects, or in `.mcp.json` in the root of one:

```json
{"mcpServers": {"freecg": {"type": "stdio", "command": "freecg", "args": ["mcp"], "tools": ["*"]}}}
```

The older `.vscode/mcp.json` is only for Copilot's local agent, which VS Code removes in February 2027. It has `servers` in place of `mcpServers` and no `tools`.

### OpenCode

```json
{"mcp": {"servers": {"freecg": {"type": "local", "command": ["freecg", "mcp"]}}}}
```

### Zed

```json
{"context_servers": {"freecg": {"command": "freecg", "args": ["mcp"]}}}
```

### Windows and WSL

An agent inside WSL needs the Linux program, and an agent on Windows the Windows one. The Windows program is slow in the Linux file system, and Git for Windows refuses such a folder until you add it to `safe.directory`.

## Index after Git operations

freeCG looks for changes before each answer, so this is optional. It helps in large repositories: after a pull or a switch of branch, the index can be ready before the agent asks. Run once in a clone, for all its worktrees:

```sh
freecg index
freecg hooks install
```

`freecg hooks remove` undoes it. [What it does](../rust/cli/README.md#index-after-git-operations)

## How the agent should use it

The server already tells the agent to ask freeCG before it searches or reads files, but not every agent passes that on. Claude Code shows it all to the model. Codex 0.180 shows the first line, which says what to do and how to call the tool. Mistral Vibe 3.2 shows the name of the server and nothing else, so it needs [a line of its own](#mistral-vibe). One line in the agent's instructions file, such as `AGENTS.md` or `CLAUDE.md`, decides it. Put it in your user-wide file for all projects, or in a repository for everyone who works there.

**freeCG first.** For large or unfamiliar code:

```text
To find or read code, call freecg_explore before grep or opening files. Use text search for logs, data and anything that is not code.
```

**As needed.** For small projects, or if you prefer the agent's own search:

```text
Use freeCG for questions that span several files: how something works, who calls a symbol, what a change affects. If you know the file or the text to look for, read or grep directly. This replaces the freeCG server's advice to call it first.
```

**No rule.** The agent follows the server's advice as it sees fit.

[Which agent saves how much with freeCG, and on what](agent-tests.md)

### Skills

You do not need one. The [freecg skill](../plugin/skills/freecg/SKILL.md) says the same as the first rule in more words. Codex, Cursor, Gemini CLI, Mistral Vibe, OpenCode and Zed document `~/.agents/skills/` as a folder for skills, so one copy in `~/.agents/skills/freecg/` is meant to serve them all. The plugin already contains it.
