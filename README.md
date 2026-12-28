# knowledge-kit

Tools that give AI agents a lasting memory in plain Markdown notes.

Your notes stay in [Obsidian](https://obsidian.md) vaults organized with [Johnny.Decimal](https://johnnydecimal.com). Agents such as Claude Code read them to resume a project, and write back what the next session needs to know. This repository contains the tools only, never the notes.

## What's inside

| Component | Role | Status |
|---|---|---|
| [`plugins/knowledge`](plugins/knowledge) | Claude Code plugin with six `memory-*` skills | Available |
| [`templates/vaults`](templates/vaults) | Two empty Obsidian vaults, ready to copy: global memory and company | Available |
| `knowledge search` | Search the vaults from a terminal | Available |
| `knowledge mcp` | Give the same search to agents over MCP | Available |

The command line and the MCP server are a single program. It only reads. It exists in two versions that behave the same, [Go](cmd/knowledge) and [Rust](crates/knowledge), while we compare the two languages: [`bench`](bench) holds the feature requests and the tests they share.

## Quick start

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

The [plugin README](plugins/knowledge/README.md) describes each skill and the folder structure your vaults need.

## The `knowledge` program

Install one of the two versions from the root of this repository. With [Go](https://go.dev/dl/) 1.26 or later:

```bash
go install ./cmd/knowledge
```

This puts `knowledge` in `~/go/bin`, which must be in your `PATH`. Or with [Rust](https://rustup.rs):

```bash
cargo install --path crates/knowledge
```

Search from a terminal:

```bash
knowledge search port windows
knowledge search invoice --vault "My Company" --limit 5
knowledge search port --project my-project --status validated
```

The search ignores case and accents, and a word also finds longer ones that start with it. Notes that contain more of the words come first, then those still in force. It looks in every vault unless you name one, and skips note templates, drawings and Syncthing conflicts. `--project` and `--status` keep only the notes whose property has exactly that value, ignoring case. The exit code is 1 when nothing is found, 2 on error.

The vault root is the one from step 2 above, then `~/knowledge`. `--root` overrides it.

`knowledge mcp` serves two read-only tools on standard input and output: `search` and `read_note`. The plugin starts it for you. For another MCP client:

```json
{ "mcpServers": { "knowledge": { "command": "knowledge", "args": ["mcp"] } } }
```

Over MCP, a search looks in `Memory` only, unless the agent names a company. To make a company unreachable, list the vaults you allow: `"args": ["mcp", "--vault", "Memory", "--vault", "My Company"]`.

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
