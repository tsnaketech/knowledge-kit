# Agent Rules

Rules for any AI agent that reads or writes in this vault.

## Where to write

- Sessions: `82 - Sessions/82.xx - project-key/`.
- Handoffs: `83 - Handoffs/83.xx - project-key/Handoff.md`.
- ADRs (`32 - Decisions`), DECs (`64 - Decision Log`) and notes in `84`, `85`, `86`: during consolidation or on request.
- Note without a clear destination: `00-09 - System/01 - Inbox`.
- Nowhere else without an explicit request.

## Before proposing

- Look for a recipe in `85 - Solutions`, then in the same category of Memory.
- Check that the approach is not in `86 - Rejected Approaches`, here or in Memory. If it is, propose it again only with a new reason (`revisit_if`).
- Rely on `validated` notes. Flag a `needs-review` note before using it, and do not follow a `draft` or `archived` note.

## Naming

- Folders: `NN-NN - Area`, `NN - Category`, `NN.NN - ID`. A number is never reused or renumbered; a new ID takes the next free number.
- Notes: explicit title, no number, unique in the vault.
- Sessions: `YYYY-MM-DD HHmm Tool - Title`. Decisions: `ADR-NNNN Title`, `DEC-NNNN Title`.
- Project key in kebab-case, identical to the repo name.
- `Project.md`, `Roadmap.md`, `Handoff.md` carry the alias `project-key Type` (for example `my-project Handoff`).

## Forbidden

- No secrets: password, token, API key, even partial.
- No personal data about clients or prospects.
- Do not delete, rename or move any note or folder without a request.
- Do not modify `.obsidian` or `.stfolder`.
- Do not copy raw transcripts.

## Style

- Content and folder names in English.
- Concise notes, without filler.

## References

- Full structure: Index (`00-09 - System/00 - Overview`).
- Working cycle: [[AI Workflow]].
