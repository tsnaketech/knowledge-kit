# knowledge-kit

Tools that give AI agents a lasting memory in plain Markdown notes.

Your notes stay in [Obsidian](https://obsidian.md) vaults organized with [Johnny.Decimal](https://johnnydecimal.com). Agents such as Claude Code and Codex read them to resume a project, and write back what the next session needs to know. This repository contains the tools only, never the notes.

## What's inside

| Component | Role | Status |
|---|---|---|
| [`plugins/knowledge`](plugins/knowledge) | Plugin for Claude Code and Codex with six `memory-*` skills | Available |
| [`templates/vaults`](templates/vaults) | Two empty Obsidian vaults, ready to copy: global memory and company | Available |
| `knowledge search` | Search the vaults from a terminal | Available |
| `knowledge handoff` | Show where a project stands | Available |
| `knowledge read` | Print a whole note | Available |
| `knowledge vaults` | List the vaults | Available |
| `knowledge mcp` | Let agents search, read notes and get handoffs over MCP | Available |

The command line and the MCP server are a single program. It only reads. Its code is in [`crates/knowledge`](crates/knowledge), its feature requests in [`docs/features`](docs/features).

## Quick start

### Claude Code

1. Install the plugin:

   ```bash
   claude plugin marketplace add tsnaketech/knowledge-kit
   claude plugin install knowledge@knowledge-kit
   ```

2. Tell Claude Code where your vaults are, in `~/.claude/CLAUDE.md`:

   ```markdown
   Vault root on this machine: /path/to/knowledge
   ```

3. Allow access to that folder, in `~/.claude/settings.json`:

   ```json
   { "permissions": { "additionalDirectories": ["/path/to/knowledge"] } }
   ```

4. Restart Claude Code, then resume a project:

   ```
   /knowledge:memory-load my-project
   ```

### Codex and the ChatGPT desktop app

Codex reads the same plugin. The Codex CLI and the ChatGPT desktop app share the settings in `~/.codex`.

1. Install the plugin, with the Codex CLI:

   ```bash
   codex plugin marketplace add tsnaketech/knowledge-kit
   codex plugin add knowledge@knowledge-kit
   ```

2. Tell Codex where your vaults are, in `~/.codex/AGENTS.md`:

   ```markdown
   Vault root on this machine: /path/to/knowledge
   ```

3. Allow writing to that folder, in `~/.codex/config.toml`. If the `[sandbox_workspace_write]` section already exists, add the line to it:

   ```toml
   [sandbox_workspace_write]
   writable_roots = ["/path/to/knowledge"]
   ```

   On Windows, use single quotes: `['C:\path\to\knowledge']`.

4. Restart Codex or the app, then resume a project:

   ```
   $knowledge:memory-load my-project
   ```

ChatGPT on the web and on mobile cannot use this setup: the vaults and the `knowledge` program are on your computer.

The [plugin README](plugins/knowledge/README.md) describes each skill and the folder structure your vaults need.

## The `knowledge` program

Each [release](https://github.com/tsnaketech/knowledge-kit/releases/latest) contains the program for 64-bit Windows and Linux (x86-64). Put it in a folder of your `PATH`.

On Windows, in PowerShell:

```powershell
$dir = "$env:LOCALAPPDATA\Programs\knowledge"
New-Item -ItemType Directory -Force $dir | Out-Null
Invoke-WebRequest -UseBasicParsing https://github.com/tsnaketech/knowledge-kit/releases/latest/download/knowledge-windows-x64.exe -OutFile "$dir\knowledge.exe"
# The first time only, then open a new terminal:
[Environment]::SetEnvironmentVariable("Path", [Environment]::GetEnvironmentVariable("Path", "User") + ";$dir", "User")
```

On Linux, if `~/.local/bin` is in your `PATH`:

```bash
mkdir -p ~/.local/bin
curl -fL https://github.com/tsnaketech/knowledge-kit/releases/latest/download/knowledge-linux-x64 -o ~/.local/bin/knowledge.new
chmod +x ~/.local/bin/knowledge.new && mv ~/.local/bin/knowledge.new ~/.local/bin/knowledge
```

To update, close the agents that use the program, then download it again. The Windows program is not signed, so Windows may show a warning.

On another system, or to build it yourself, use [Rust](https://rustup.rs):

```bash
cargo install --locked --git https://github.com/tsnaketech/knowledge-kit knowledge
```

Search from a terminal:

```bash
knowledge search port windows
knowledge search invoice --vault "My Company" --limit 5
knowledge search port --project my-project --status validated
```

The search ignores case and accents, and a word also finds longer ones that start with it. Notes that contain more of the words come first, then those still in force. It looks in every vault unless you name one, and skips note templates, drawings and Syncthing conflicts. `--project` and `--status` keep only the notes whose property has exactly that value, ignoring case. The exit code is 1 when nothing is found, 2 on error.

Show the handoff of a project, by its whole key:

```bash
knowledge handoff my-project
```

If several vaults hold a handoff for that key, the program names them instead of choosing: add `--vault`. It warns you when Syncthing left a conflict copy next to the handoff. The exit codes are the same.

List the vaults, or print a note that a search found, without the line number:

```bash
knowledge vaults
knowledge read "My Company" "80-89 - AI/85 - Solutions/Local port already in use.md"
```

The vault root is the one from step 2 of the quick start, then `~/knowledge`. `--root` overrides it.

`knowledge mcp` serves three read-only tools on standard input and output: `search`, `read_note` and `handoff`. The plugin starts it for you. For another MCP client:

```json
{ "mcpServers": { "knowledge": { "command": "knowledge", "args": ["mcp"] } } }
```

Over MCP, `search` and `handoff` look in `Memory` only, unless the agent names a company. To make a company unreachable, list the vaults you allow: `"args": ["mcp", "--vault", "Memory", "--vault", "My Company"]`.

## How it works

```
memory-load  →  work  →  memory-save  →  memory-consolidate
```

- **Load** reads the project's handoff and its latest session.
- **Save** writes a session note and updates the handoff.
- **Consolidate** turns sessions into decisions, lessons and solutions.

`memory-search`, `memory-review` and `memory-archive` find, check and tidy up what has accumulated.

## Principles

- **You approve what lasts.** Decisions, lessons, fixes and archiving are proposed first, and written only after you agree.
- **Plain files.** Everything is Markdown: readable without these tools, and easy to sync or back up.
- **Separate vaults.** One global vault, plus one per company, so that confidential details stay where they belong.
- **No secrets in notes.** The skills are told never to save passwords, tokens or client data. This is an instruction to the agent, not a technical barrier: review what gets written.

## License

Copyright (c) 2026 tsnaketech

The files in this repository are subject to the terms of the [Mozilla Public License, v. 2.0](LICENSE), unless stated otherwise. You can also obtain a copy at https://mozilla.org/MPL/2.0/.

In short: you may use these tools anywhere, including in closed products. If you distribute modified versions of these files, you must publish those files under the same license. The license text prevails over this summary.
