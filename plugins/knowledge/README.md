# knowledge

Six skills that give AI agents (Claude Code, Codex) a memory in Obsidian vaults organized with Johnny.Decimal.

| Skill | Role | Writes? |
|---|---|---|
| `memory-load` | Resume a project | No |
| `memory-search` | Find something already known | No |
| `memory-save` | Save the session and the handoff | Yes |
| `memory-consolidate` | Sort sessions into decisions, lessons and solutions | After approval |
| `memory-review` | Audit the memory | After approval |
| `memory-archive` | Archive what is inactive | After approval |

The skills are written in English. They answer in your language and write notes in the language your vault uses.

## Install in Claude Code

```bash
claude plugin marketplace add tsnaketech/knowledge-kit
claude plugin install knowledge@knowledge-kit
```

## Install in Codex

```bash
codex plugin marketplace add tsnaketech/knowledge-kit
codex plugin add knowledge@knowledge-kit
```

The ChatGPT desktop app shares these settings. ChatGPT on the web does not: it cannot reach local vaults.

## Configure

In `~/.claude/CLAUDE.md` for Claude Code, `~/.codex/AGENTS.md` for Codex:

```markdown
Vault root on this machine: /path/to/knowledge
```

The French line `Racine des coffres sur cette machine : /path/to/knowledge` works too.

Then allow access to that folder. For Claude Code, in `~/.claude/settings.json`:

```json
{ "permissions": { "additionalDirectories": ["/path/to/knowledge"] } }
```

For Codex, in `~/.codex/config.toml`:

```toml
[sandbox_workspace_write]
writable_roots = ["/path/to/knowledge"]
```

## MCP server

The plugin also starts `knowledge mcp`, which lets the agent search and read the vaults without direct access to the files. It needs the `knowledge` program on your `PATH`: see the [installation steps](../../README.md#the-knowledge-program). Without it, the agent reports that the `knowledge` server failed to start, and the skills keep working.

## Expected structure

```
knowledge/
├── Memory/          global vault
├── <Company>/       one vault per company
└── Template/        empty model, ignored
```

Each vault contains `00-09 - System`, `80-89 - AI` and `90-99 - Archives`. Note templates live in `00-09 - System/02 - Templates`.

## Update

Bump `version` in `.claude-plugin/plugin.json` with every change, then on each machine:

```bash
claude plugin marketplace update knowledge-kit
claude plugin update knowledge@knowledge-kit
```

For Codex:

```bash
codex plugin marketplace upgrade knowledge-kit
codex plugin add knowledge@knowledge-kit
```

## License

Copyright (c) 2026 tsnaketech

The files in this plugin are subject to the terms of the [Mozilla Public License, v. 2.0](LICENSE). You can also obtain a copy at https://mozilla.org/MPL/2.0/.
