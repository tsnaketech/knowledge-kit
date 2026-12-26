# knowledge

Six skills that give AI agents (Claude Code, Codex) a memory in Obsidian vaults organized with Johnny.Decimal.

| Skill | Role | Writes? |
|---|---|---|
| `knowledge-load` | Resume a project | No |
| `knowledge-search` | Find something already known | No |
| `knowledge-save` | Save the session and the handoff | Yes |
| `knowledge-consolidate` | Sort sessions into decisions, lessons and solutions | After approval |
| `knowledge-review` | Audit the memory | After approval |
| `knowledge-archive` | Archive what is inactive | After approval |

The skills are written in English. They answer in your language and write notes in the language your vault uses.

## Install in Claude Code

```bash
claude plugin marketplace add tsnaketech/knowledge-kit
claude plugin install knowledge@knowledge-kit
```

## Configure

In `~/.claude/CLAUDE.md`:

```markdown
Vault root on this machine: /path/to/knowledge
```

The French line `Racine des coffres sur cette machine : /path/to/knowledge` works too.

In `~/.claude/settings.json`:

```json
{ "permissions": { "additionalDirectories": ["/path/to/knowledge"] } }
```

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
