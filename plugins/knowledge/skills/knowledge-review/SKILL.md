---
name: knowledge-review
description: "Audit the Obsidian vaults: contradictions, stale handoffs, duplicates, broken links, forgotten secrets, outdated Index; fix after approval. Use on request: \"audit the memory\", monthly review, « audite la mémoire », « revue mensuelle »."
---

# knowledge-review

Check that what agents read is still true, safe and easy to find. The audit only reads. Fixes come after approval.

This skill checks the existing memory. It does not sort `raw` sessions: that is the job of `knowledge-consolidate`.

**Language.** Reply in the user's language. Write notes in the language the vault already uses, and keep the headings of its templates as they are. Headings are named here in English, with the French equivalent when it helps.

## 1. Scope

**Vault root.** Look for it in this order:

1. The line "Racine des coffres sur cette machine" or "Vault root on this machine" in the global instructions (`~/.claude/CLAUDE.md` or `~/.codex/AGENTS.md`).
2. `~/knowledge`, then `~/Knowledge`.

Not found: ask for the path and stop there. Never write somewhere else instead.

**Vaults.** Every folder directly under the root that contains `80-89 - AI` is a vault. `Memory` is the global vault; every other vault belongs to one company and carries its name. Ignore `Template`, which is an empty model.

Audit the vaults that are present, or only the requested one. List the ones that were audited: a vault missing from the machine cannot be detected. Ignore hidden folders (`.obsidian`, `.stfolder`, `.stversions`, `.trash`).

## 2. Mechanical checks

Run them with a throwaway script, written outside the vaults, rather than by reading.

**Security**

- Secret patterns: API keys, tokens, private keys, passwords, connection strings.
- Email addresses and phone numbers of clients or prospects.
- Anything from a client's penetration test: report, vulnerability, access, scope.

Never copy a secret that was found, in the answer or anywhere else: give the file, the line and the type.

**Integrity**

- `*.sync-conflict-*` files.
- Empty notes, invalid YAML properties, Templater code (`<% ... %>`) left in a note.
- `[[...]]` links to a note missing from the vault. Ignore those inside code.
- Duplicate note names. `Project`, `Handoff` and `Roadmap` repeat by design.
- Aliases used twice, or identical to the name of another note.

**Structure**

- Folders outside the format (`NN-NN - Name`, `NN - Name`, `NN.NN - Name`), duplicate numbers.
- Duplicate ADR or DEC numbers.
- Cards in `84`, `85` and `86` without a `status`, or with a value other than `draft`, `validated`, `needs-review`, `superseded`, `archived`. `superseded` without `superseded_by`. `archived` outside `90-99 - Archives`, and the reverse.
- Numbered folders missing from the Index, or listed in the Index and gone.
- `Tree Structure` out of date with the vault.
- Templates and shared notes (`AI Workflow`, `Archiving Rules`) that differ between companies. `Agent Rules` and `AGENTS.md` may differ by a company-specific rule: report it, without calling it an error.

**Freshness**

- Handoff older than the project's latest session, or not updated for 30 days while `Project.md` is `active`.
- `raw` sessions older than 14 days: suggest `knowledge-consolidate`.
- Notes in `01 - Inbox` for more than 7 days.
- Cards in `84`, `85` and `86` marked `needs-review`: to retest or replace. `draft` for more than 14 days: suggest `knowledge-consolidate`.
- `done` or `cancelled` projects still in zone 70.
- Placeholders such as "À préciser" or "To be specified" in `Project.md` and `Company Context.md`.

For age, trust the properties (`updated`, `date`, `started`) before the file date, which synchronization can change.

## 3. Content checks

Read the notes that agents load (`81 - Agent Brief` of each vault, the `AGENTS.md` files, the handoffs), the accepted ADRs and DECs, then `84`, `85` and `86` of each vault. Look for:

- **Contradictions**: a rule contradicted by a more recent accepted decision, two incompatible accepted decisions, a company rule that goes against a global rule.
- **Outdated statements**: a tool, path, status or project that no longer matches the rest of the notes.
- **Duplicates**: two lessons or two solutions on the same subject, a lesson already promoted (`promoted_to` filled in) and still detailed.
- **Rejected approaches to revisit**: the `revisit_if` condition is now met.
- **Wrong vault**: a company-specific note in Memory, a general rule in a company's vault, or the same `84`, `85` or `86` card in two vaults.
- **Brief too long**: the notes loaded at startup must stay short. Suggest what to remove if together they exceed about 200 lines.

Quote both passages for each contradiction. Present a doubt as a doubt: an old note is not wrong because it is old.

## 4. Report

Answer in the conversation, without creating a note. Start with one sentence of overall assessment, then a numbered table sorted by severity:

| No. | Severity | Finding | File | Proposed fix |
|---|---|---|---|---|

- **Urgent**: secret, client data, penetration test material, synchronization conflict.
- **To fix**: contradiction, stale handoff, broken link, invalid property.
- **To improve**: duplicate, outdated Index or tree, missing information.

Group identical findings on one line. End with the checks that found nothing, in one sentence, and with what could not be checked. If all is well, say so without inventing findings.

Then ask which numbers to fix. In a scheduled run, with nobody to answer, stop at the report.

## 5. Fix what was approved

- Change only the notes behind the approved numbers, and reread each note just before.
- Accepted decision: never change its text. Propose a new decision that replaces it.
- Solution or lesson that no longer applies: set it to `needs-review`, without changing its content, until it is tested again.
- Duplicate: merge into the most complete note, then ask before deleting the other.
- Synchronization conflict: show the differences and let the user choose.
- Secret: replace it with a neutral mention. Warn that it must be revoked, because it remains on the other machines, in Syncthing's versions and possibly in Git history.
- `Tree Structure`: the user regenerates it in Obsidian with `Template Tree Structure`.
- Finished project: follow `Archiving Rules`, without renaming the folder.
- No deletion, renaming or move without explicit agreement for that file.
- Do not touch `.obsidian`, `.stfolder` or `.stignore`.

Run the relevant checks again after fixing, then list what was changed and what remains open.
