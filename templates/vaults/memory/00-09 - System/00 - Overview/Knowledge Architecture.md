---
type: architecture
updated:
---
# Knowledge Architecture

Overview: the Obsidian vaults, the reference base, the shared rules, the repos and the agents.

![[Knowledge Architecture.excalidraw]]

## Boundary rule

- Concerns a single company → its vault.
- Concerns you, or several companies → Memory.
- Reusable knowledge → reference base, for example a general note-taking app.
- Rule to apply every time → standard or skill, in a repo.

## Flow

1. The agent starts in a repo; `CLAUDE.md` / `AGENTS.md` points to the vaults.
2. It reads Memory (global `81 - Agent Brief`), then the company (`81 - Agent Brief`, project handoff).
3. It writes its session (`82`) and rewrites the handoff (`83`) in the vault where the subject lives.
4. Raw transcripts stay outside the vaults.
5. The reference templates live in Memory and are copied to the companies; the copies are not edited.
6. A lesson (`84`) is promoted to the reference base, a standard or a skill; a solution (`85`) that has become reference knowledge, to that base. Rejected approaches (`86`) stay in Memory.
7. No `[[ ]]` links between vaults: Obsidian does not resolve them.
