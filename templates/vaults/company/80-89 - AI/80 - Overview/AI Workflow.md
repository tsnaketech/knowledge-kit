# AI Workflow

Working cycle with AI agents (Claude Code, Codex) in this vault.

## 1. Starting a session

The agent reads, in this order:

1. The global preferences of the Memory vault, through `~/.claude/CLAUDE.md` or `~/.codex/AGENTS.md`.
2. [[Agent Rules]].
3. [[Company Context]].
4. The project's handoff: `83 - Handoffs/83.xx - project-key/Handoff.md`.
5. The project note: `Project.md` in `7x.xx - project-key`. For a live product, `20 - Overview` and `30 - Overview`.

## 2. Ending a session

1. Create the session note in `82 - Sessions/82.xx - project-key`, with `Template Session` and `status: raw`. If the ID does not exist, create it with the next free number.
2. Rewrite `Handoff.md` in `83 - Handoffs/83.xx - project-key`, with `Template Handoff`. Replace its content, do not append.

## 3. Weekly consolidation

For each session with `status: raw`:

| What the session contains | Where it goes |
|---|---|
| Technical decision | ADR in `32 - Decisions` (`ADR-NNNN Title`), with a link to the session |
| Non-technical decision | DEC in `64 - Decision Log` (`DEC-NNNN Title`) |
| Lasting fact about a project | Its `Project.md` note |
| Lasting fact about a product | Areas `20-29` and `30-39` |
| Lasting fact about the company | [[Company Context]] |
| Lesson specific to the company | `84 - Lessons Learned` |
| Verified recipe specific to the company | `85 - Solutions` |
| Approach rejected by the company | `86 - Rejected Approaches` |
| Lesson, recipe or rejected approach that applies everywhere | Same categories of the Memory vault, without confidential details |
| Rule to apply every time | Standard or skill shared by all projects |

Then set the session to `status: consolidated`.

## 4. Raw transcripts

Transcripts stay in `~/.claude/projects` and `~/.codex/sessions`. They are never copied into the vault: they contain tool output (paths, tokens, data), and the vault is synced and exported to Git.
