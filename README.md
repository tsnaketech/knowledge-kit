# knowledge-kit

Tools that give AI agents a lasting memory in plain Markdown notes.

Your notes stay in [Obsidian](https://obsidian.md) vaults organized with [Johnny.Decimal](https://johnnydecimal.com). Agents such as Claude Code read them to resume a project, and write back what the next session needs to know. This repository contains the tools only, never the notes.

## What's inside

| Component | Role | Status |
|---|---|---|
| [`plugins/knowledge`](plugins/knowledge) | Claude Code plugin with six `memory-*` skills | Available |
| [`templates/vaults`](templates/vaults) | Two empty Obsidian vaults, ready to copy: global memory and company | Available |
| `knowledge search` | Search the vaults from a terminal | Planned |
| `knowledge mcp` | Give the same search to agents over MCP | Planned |

The command line and the MCP server will be a single program, written in Rust.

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
