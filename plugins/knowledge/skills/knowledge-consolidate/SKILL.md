---
name: knowledge-consolidate
description: "Sort the \"raw\" session notes of the Obsidian vaults and propose ADRs, DECs, lessons, solutions and rejected approaches, written after approval. Use on request: \"consolidate the memory\", weekly review, « consolide la mémoire », « revue hebdomadaire »."
---

# knowledge-consolidate

Turn sessions into lasting memory. Agents will follow what is written here: nothing is written before the user approves it.

**Language.** Reply in the user's language. Write notes in the language the vault already uses, and keep the headings of its templates as they are. Headings are named here in English, with the French equivalent when it helps.

## 1. Find the sessions

**Vault root.** Look for it in this order:

1. The line "Racine des coffres sur cette machine" or "Vault root on this machine" in the global instructions (`~/.claude/CLAUDE.md` or `~/.codex/AGENTS.md`).
2. `~/knowledge`, then `~/Knowledge`.

Not found: ask for the path and stop there. Never write somewhere else instead.

**Vaults.** Every folder directly under the root that contains `80-89 - AI` is a vault. `Memory` is the global vault; every other vault belongs to one company and carries its name. Ignore `Template`, which is an empty model.

In each vault, list the notes in `80-89 - AI/82 - Sessions/` whose `status` property is `raw`, oldest first. Limit this to the requested vault or project, if there is one.

Add the cards in categories `84`, `85` and `86` (zone `80-89 - AI` of each selected vault) whose `status` is `draft`: they are waiting for approval too.

No `raw` session and no `draft` card: say so and stop. More than ten: handle the ten oldest and announce the rest.

If `Memory` is not present on the machine, handle only what goes into the company's vault, say what remains to be done and leave those sessions `raw`.

## 2. Classify each item

| Content | Destination | Template |
|---|---|---|
| A company's technical decision | Its vault, `30-39 - Engineering/32 - Decisions` | Template ADR |
| A company's non-technical decision | Its vault, `60-69 - Log/64 - Decision Log` | Template Decision |
| A decision that applies everywhere | `Memory/60-69 - Log/64 - Decision Log` | Template Decision |
| A lasting preference or rule | `Memory/80-89 - AI/81 - Agent Brief`, with a link to the DEC | none |
| A lasting fact about a project | Its `Project.md` | none |
| A lasting fact about a company | Its `Company Context.md` | none |
| A lesson | `80-89 - AI/84 - Lessons Learned` of the right vault | Template Lesson |
| A recipe that solved a problem | `80-89 - AI/85 - Solutions` of the right vault | Template Solution |
| A rejected approach | `80-89 - AI/86 - Rejected Approaches` of the right vault | Template Rejected Approach |
| A choice, version or constraint of one of the project's technologies | The company's vault, `33 - Stack` | none |
| An operating procedure to repeat | The company's vault, `37 - Runbooks` | none |

The prefixes `[ADR]`, `[DEC]`, `[Global]`, `[Solution]` and `[Rejected]` (or `[Écartée]`) in the sessions are hints, not orders: reclassify when the content says otherwise.

**Right vault for `84`, `85` and `86`**: a card specific to a company, its product or its infrastructure stays in that company's vault. A card that applies everywhere goes to `Memory`, without confidential detail. In doubt, propose it in the company and say so. Do not create the same card in two vaults.

Most items do not deserve a note. Keep what will change a decision or prevent a mistake later. Drop what is trivial, temporary, or already said by the code or Git.

## 3. Look for existing notes

For each selected item, look in the destination for a note on the same subject:

- **Already covered**: create nothing.
- **Completes a lesson or a solution**: propose to change the existing note.
- **Contradicts an accepted DEC or ADR**: propose a new decision that replaces it. Never change the text of an accepted decision.
- **Contradicts another session**: show both and ask.

## 4. Propose, then wait

Show a numbered table: number, title, destination, action (create, change, replace, validate), source session, one-line reason. Add what was dropped, in one sentence.

Ask which numbers to approve, and write nothing before the answer. In a scheduled run, with nobody to answer, stop at the table.

## 5. Write what was approved

- Start from the template in `00-09 - System/02 - Templates` of the destination vault. Replace the Templater code (`<% ... %>`) with real values and remove the `%% ... %%` comments.
- ADR and DEC: `ADR-NNNN Title` or `DEC-NNNN Title`, with the number that follows the highest one in the vault. A number is never reused.
- Lesson, solution, rejected approach: name the note after the lesson, the problem or the approach, in one short phrase, without a number. Set `status: validated`, since the user has just approved it.
- Approved `draft` card: change its `status` to `validated`. Refused: ask whether to correct, archive or delete it.
- Card that replaces another: in the old one, set `status: superseded` and put the link to the new one in `superseded_by`.
- No forbidden character in names: `\ / : * ? " < > | # ^ [ ]`. The name must be unique in the vault.
- Replacing a decision: fill in `supersedes` in the new one; in the old one, change only `status: superseded` and `superseded_by`.
- Link to the session: `[[name]]` if it is in the same vault. Otherwise plain text such as `<Company>, session 2026-12-21 2345 ...`, because Obsidian links do not cross vaults.

Memory is read from every company: put no confidential detail about a company or a client in it. In every vault: no secret, no personal data about clients, nothing from a penetration test.

## 6. Close the sessions

In each session that was fully handled, add links to the created notes in the decisions section (`Décisions`), then set `status` to `consolidated`. A session with nothing left to keep also becomes `consolidated`, if the user agrees. A session handled in part stays `raw`.

Do not change the rest of the note, delete it or move it.

## 7. Report

- Notes created and changed, by vault.
- Sessions consolidated and sessions remaining.
- Lessons or solutions mature enough for the user's reference notes (Joplin, for example) or for a standard or skill to apply every time: suggest them without copying them. The user decides, then `promoted_to` is filled in.
