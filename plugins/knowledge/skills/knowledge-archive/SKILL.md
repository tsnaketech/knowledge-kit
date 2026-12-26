---
name: knowledge-archive
description: "Archive finished projects and inactive notes of the Obsidian vaults into 90-99, after approval, repairing the links. Use on request: \"archive this project\", \"put away what is obsolete\", « archive ce projet », « range ce qui est obsolète »."
---

# knowledge-archive

Take what is no longer useful out of sight, without losing anything. Archiving means moving: never deleting or renaming.

Archive what is inactive, not what is old.

**Language.** Reply in the user's language. Write notes in the language the vault already uses, and keep the headings of its templates as they are. Headings are named here in English, with the French equivalent when it helps.

## 1. Scope

**Vault root.** Look for it in this order:

1. The line "Racine des coffres sur cette machine" or "Vault root on this machine" in the global instructions (`~/.claude/CLAUDE.md` or `~/.codex/AGENTS.md`).
2. `~/knowledge`, then `~/Knowledge`.

Not found: ask for the path and stop there. Never write somewhere else instead.

**Vaults.** Every folder directly under the root that contains `80-89 - AI` is a vault. `Memory` is the global vault; every other vault belongs to one company and carries its name. Ignore `Template`, which is an empty model.

Read `90-99 - Archives/90 - Overview/Archiving Rules.md` in the vault concerned. If it differs from this skill, that note prevails, except on one point: it asks to move items from Obsidian so that links follow. Here the move is done by command, so step 5 repairs the links.

## 2. Find the candidates

Handle only the requested item, if there is one. Otherwise, look for:

| Item | Sign | Destination |
|---|---|---|
| Project `7x.xx - key` | `status: done` or `cancelled` in `Project.md` | `91 - Projects` |
| Folders `82.xx - key` and `83.xx - key` | The project or subject is archived | `92 - AI` |
| Single note: lesson, solution, note in a zone | No longer applies: abandoned tool, replaced content, `superseded` card | `93 - Notes` |

`Memory` has no `91 - Projects`: its subjects only have `82.xx` and `83.xx` folders.

**Never archive**

- ADRs (`32`) and DECs (`64`): a replaced decision stays in place with `status: superseded`.
- Meetings, journal and reviews (`60-69`).
- The notes in `00-09 - System` and `81 - Agent Brief`, and the `AGENTS.md` files.
- An `active` or `paused` project, even without recent activity: ask whether it is finished.
- A `needs-review` card: it is waiting for another test, not for storage.
- A rejected approach (`86`) that still holds: its purpose is precisely to stay visible.

## 3. Check before proposing

- Sessions still `raw` in the project: suggest `knowledge-consolidate` first, otherwise their decisions would be lost from sight.
- Actions or blockers still open in the handoff: show them.
- Product in service that came out of the project: its description stays in `20-29` and `30-39`.
- `*.sync-conflict-*` file in the folder: stop for this item and report it.
- An item with the same name already exists in the archives: stop and ask.

## 4. Propose, then wait

Numbered table: item, reason, destination, links to repair, points to settle first. List doubtful cases separately, as questions.

Move nothing before the user has chosen the numbers. In a scheduled run, stop at the table.

Ask that the notes concerned be closed in Obsidian, and that no other session be working on this project.

## 5. Archive what was approved

One item at a time:

1. **Properties.** Project: check `status` (`done` or `cancelled`) and fill in `end` if the user gives the date. Single note: add `archived_from` with its original category, for example `14 - Market Research`. Card in `84`, `85` or `86`: also set `status` to `archived`, keeping `superseded_by` if it is filled in.
2. **List the links** `[[...]]` and `![[...]]` in the vault whose target contains the old path.
3. **Move** the whole folder or the note, without changing its name or number. That number is never reassigned.
4. **Repair the links**: replace the old path with the new one, only inside links. A link by plain note name does not need to change.
5. **Check**: same number of files before and after, no link left to the old path, no new broken link. On failure, put the item back, undo the changed links and say so.

Do not touch `.obsidian`, `.stfolder` or `.stignore`. If the system refuses to delete the old location, stop and report both copies.

## 6. Report

- Items archived, with the old and new locations.
- Links repaired, and plain-text mentions to review (Index, `Company Context`, handoffs of other projects).
- Repository `AGENTS.md` files that still point to the old path: report them, without changing them.
- `Tree Structure` to regenerate in Obsidian with `Template Tree Structure`.
- Items left in place, with the reason.

To unarchive, do the reverse: same name, same number, links repaired, `archived_from` removed. A card from `84`, `85` or `86` goes back to `needs-review`, because it must be checked again.
