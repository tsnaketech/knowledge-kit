---
name: knowledge-save
description: "Save the work session to the Obsidian vaults: write the session note (82) and rewrite the handoff (83). Use at the end of a session or on request: \"save the session\", \"update the handoff\", « sauvegarde la session », « mets à jour le handoff »."
---

# knowledge-save

Leave the next session everything it needs to resume without asking again. Two writes only: one session note and `Handoff.md`.

**Language.** Reply in the user's language. Write notes in the language the vault already uses, and keep the headings of its templates as they are. Headings are named here in English, with the French equivalent when it helps.

## 1. Find the root and the project

**Vault root.** Look for it in this order:

1. The line "Racine des coffres sur cette machine" or "Vault root on this machine" in the global instructions (`~/.claude/CLAUDE.md` or `~/.codex/AGENTS.md`).
2. `~/knowledge`, then `~/Knowledge`.

Not found: ask for the path and stop there. Never write somewhere else instead.

**Vaults.** Every folder directly under the root that contains `80-89 - AI` is a vault. `Memory` is the global vault; every other vault belongs to one company and carries its name. Ignore `Template`, which is an empty model.

Project key: the one the user gives, otherwise the name of the Git repository, in kebab-case.

Vault:

- The project already has a folder ending with ` - <key>` in `7x`, `82` or `83`: use that vault.
- The subject concerns a single company: use that company's vault.
- The subject concerns no company (tools, personal setup): use `Memory`.
- In doubt: ask. Do not guess the company.

## 2. Find or create the folders

- `80-89 - AI/82 - Sessions/82.xx - <key>/`
- `80-89 - AI/83 - Handoffs/83.xx - <key>/`

If one is missing, create it with the number that follows the highest one ever used, archives included (`90-99 - Archives/92 - AI`). A number is never reused. The `82.xx` and `83.xx` numbers of one project may differ.

## 3. Gather the facts

- Real date and time: the `date` command, never from memory. `started` is the time the session began if known, otherwise the current time.
- In a repository: `git branch --show-current`, `git status --short`, `git log` for the session's commits.
- In the conversation: goal, work done, decisions, failed attempts, what remains.

Write only what actually happened. Separate what was tested from what was not. An agent's proposal that the user did not approve is not a decision.

## 4. Write the session note

Take the properties and sections from `00-09 - System/02 - Templates/Template Session.md` in the target vault. Replace the Templater code (`<% ... %>`) with real values and remove the `%% ... %%` comments.

Name: `YYYY-MM-DD HHmm Tool - Title.md`, for example `2026-12-21 2345 Claude Code - Auth rewrite.md`. Avoid characters that Windows forbids and those that break Obsidian links: `\ / : * ? " < > | # ^ [ ]`.

- `tool`: `claude`, `claude-code` or `codex`. `model`: only if known.
- `status: raw`
- **Decisions** (`Décisions`): one line per approved decision, with its reason, prefixed with `[ADR]` (technical), `[DEC]` (non-technical) or `[Global]` (applies to every company).
- **Problems** (`Problèmes rencontrés`): the problem, the cause, the solution. Prefix a verified recipe with `[Solution]`, and an abandoned approach with `[Rejected]` (`[Écartée]` in a French vault), with the reason.

`knowledge-consolidate` relies on these prefixes. Do not create any ADR, DEC, lesson or solution here.

Aim for one page. No transcript, no long code excerpts or command output: point to the file or the commit.

If the session was already saved in this conversation, reread the note's `status`:

- `raw`: update the same note instead of creating a second one.
- `consolidated`: do not change it. Create a new note that covers only the work done since, with a link to the previous one in the goal section (`Objectif`). `started` is then the time the work resumed.

## 5. Rewrite the handoff

Reread `Handoff.md` just before writing.

- If it points to a session more recent than the one loaded at the start, another session ran in between: show both states and ask how to merge them.
- If a `*.sync-conflict-*` file is present: report it and ask, do not delete it.

Then rewrite the whole content from `Template Handoff.md`: replace, do not append. Carry over the blockers and steps of the old handoff that still hold.

- `aliases`: `<key> Handoff`. `updated`: today's date.
- **Current state** (`État actuel`): what works, what is in progress, what is broken.
- **Latest session** (`Dernière session`): link `[[session note name]]`.
- **Next step** (`Prochaine étape`): a concrete first action, with the file or command involved.
- **Blockers** (`Points bloquants`): what is waiting for an answer or for someone else.

## 6. Check before finishing

Reread both notes and make sure they contain:

- no secret: password, token, API key, connection string, even partial;
- no personal data about a client or prospect;
- nothing from a client's penetration test: report, vulnerability, access, scope;
- no information from an employer without explicit permission.

Replace anything found with a neutral description and tell the user.

## 7. Report

In a few lines: the two files written, the next step recorded, the number of decisions to consolidate, and what was left out or remains uncertain.
