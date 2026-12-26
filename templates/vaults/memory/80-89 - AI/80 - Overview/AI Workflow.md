# AI Workflow — global

Overall diagram: [[Knowledge Architecture]].

## 1. Loading at startup

1. `Memory/80-89 - AI/81 - Agent Brief`: global rules and preferences.
2. `<Company>/80-89 - AI/81 - Agent Brief`: `Agent Rules` and `Company Context` of the company concerned.
3. The `Handoff.md` of the current subject (`83 - Handoffs/83.xx - key`), in the vault where the subject lives.
4. The project's `Project.md` note, if it is a project.

Entry point to configure: `~/.claude/CLAUDE.md` and `~/.codex/AGENTS.md` give the vault root and import the notes of `81 - Agent Brief`.

## 2. Where a session lives

- Subject that belongs to a company (project or product): the company's vault, `82 - Sessions`.
- Subject that belongs to no company (organizing tools, personal setup): this vault, `82 - Sessions`.

## 3. Consolidation

| Session content | Destination |
|---|---|
| Global decision | `64 - Decision Log` of this vault |
| A company's decision | ADR (`32`) or DEC (`64`) of the company's vault |
| Lasting preference or rule | `81 - Agent Brief`, with a link to the DEC |
| Lesson that applies everywhere | `84 - Lessons Learned` |
| Verified recipe that applies everywhere | `85 - Solutions` |
| Rejected approach that applies everywhere | `86 - Rejected Approaches` |
| Lesson, recipe or approach specific to a company | `84`, `85` or `86` of the company's vault |

## 4. Promoting lessons

- Reusable knowledge → reference base.
- Rule to apply every time → standard or skill, in a repo.
- Fill in `promoted_to` in the lesson.

## 5. Raw transcripts

They stay in `~/.claude/projects` and `~/.codex/sessions` and are never copied into a vault.
