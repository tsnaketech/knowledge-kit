# Index — Memory

Global memory of my AI agents (Claude, Claude Code, Codex): preferences, rules, decisions and lessons shared by all companies, and work that belongs to no company. Organized with Johnny.Decimal.

The numbers match those of the company vaults: `64` = decisions, `81` = what agents read at startup, `82` = sessions, `83` = handoffs.

## Structure

- `00-09 - System`: how the vault works.
  - `00 - Overview`: this note and the overview of the vault.
    - [[Tree Structure]]: folder tree of the vault, generated with `Template Tree Structure` (Templater).
    - [[Knowledge Architecture]]: overall diagram and boundary rule.
  - `01 - Inbox`: notes to sort.
  - `02 - Templates`: note templates (Templater syntax) — Decision, Session, Handoff, Lesson, Solution, Rejected Approach.
  - `03 - Attachments`: attachments.
- `60-69 - Log`
  - `62 - Journal`: daily notes unrelated to a company, named `YYYY-MM-DD`.
  - `64 - Decision Log`: global decisions, named `DEC-NNNN Title`. A company's decisions stay in its vault.
- `80-89 - AI`
  - `80 - Overview`: global `AI Workflow` and `Memory Lifecycle`.
  - `81 - Agent Brief`: read at startup by all agents. `Agent Rules`, `Communication Preferences`, `Development Preferences`, `Working Methods`.
  - `82 - Sessions`: sessions unrelated to a company, one ID per subject (`82.01 - subject-key`).
  - `83 - Handoffs`: one ID per subject containing `Handoff.md`, alias `key Handoff`.
  - `84 - Lessons Learned`: one note per lesson, property `kind: lesson | pitfall | practice`.
  - `85 - Solutions`: verified recipes, one note per problem solved, named after the problem. The general lesson stays in `84`; reference knowledge is promoted to the reference base.
  - `86 - Rejected Approaches`: approaches considered then rejected, with the reason and what would justify reconsidering them.
  - A note specific to a company goes in the same categories of its vault; what applies everywhere goes here.
  - Notes in `84`, `85` and `86` have a `status`: `draft`, `validated`, `needs-review`, `superseded` or `archived`. See [[Memory Lifecycle]].
- `90-99 - Archives`
  - `90 - Overview`: `Archiving Rules`.
  - `92 - AI`: archived `82.xx` and `83.xx` folders.
  - `93 - Notes`: single inactive notes.

## Rules

- Folders: `NN-NN - Name` for an area, `NN - Name` for a category, `NN.NN - Name` for an ID, in English, with " - " after the number, without emoji.
- The vault root contains only areas, plus `AGENTS.md`.
- A number is never reused or renumbered.
- Notes: explicit title, no number, unique name in the vault.
- A DEC is no longer edited: after a change of mind, a new DEC replaces it (`status: superseded`). The rule in force is in `81 - Agent Brief`, with a link to the DEC.
