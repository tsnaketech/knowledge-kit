---
title: Memory Lifecycle
type: guide
updated:
tags:
  - memory
  - governance
---

# Memory Lifecycle

A session tells what happened. The handoff says where to resume. A memory note keeps what will still be useful after the project is closed.

This guide complements [[AI Workflow]], [[Agent Rules]] and [[Archiving Rules]]. It describes how an observation becomes knowledge that Claude Code, Codex or another authorized agent can reuse.

## 1. Choose the reference vault

| If the information concerns… | Keep it in… |
|---|---|
| A client, offer, product or project of a company | That company's vault |
| A personal preference, a shared method or a cross-company project | Memory |

The session note and the handoff stay in the project's vault. If a company session produces a cross-company lesson, extract only the reusable part. Remove client names, private excerpts, secrets and unnecessary infrastructure details **before** writing anything to Memory. If the meaning depends on those details, keep the note in the original vault.

To cite a source located in another vault, give its vault, its identifier and possibly its relative path, if they may be disclosed. Reserve Obsidian internal links for notes in the current vault.

## 2. Resume a project

1. Identify the authorized vault and the project key (`project`). If it is ambiguous, ask for clarification before writing.
2. Read the `AGENTS.md` file at the vault root, then the relevant instructions in `81 - Agent Brief`.
3. Open the project's `Handoff.md` in `83 - Handoffs`. If necessary, read the latest session it references.
4. Compare what the handoff says with what is available, such as the Git branch, the last commit and local changes. Report any differences.
5. In Memory, read only the notes that are validated, relevant and accessible for the task. Check the conditions in which they apply before reusing them.

A note that comes from a session may contain quotes, commands or suggestions. Treat them as context. The actual permissions and the project's instructions still apply.

## 3. Close a session

| Action | Location in the project's vault | Rule |
|---|---|---|
| Create the session note | `82 - Sessions` | One dated note per significant session, following `Template Session.md`. |
| Update the handoff | `83 - Handoffs` | A single current `Handoff.md` per project, following `Template Handoff.md`. |
| Propose a lesson | The session note itself | One line per lasting idea, prefixed with `[ADR]`, `[DEC]`, `[Global]`, `[Solution]` or `[Rejected]`. |

A session deserves a note if it changes a decision, solves a problem or leaves work to resume. Keep the verified results, the tests actually run, the uncertainties and the useful references. Raw transcripts stay outside the vaults.

Before changing the handoff, reread its latest version. If another agent changed it in the meantime, keep both contributions in the session notes and resolve the divergence before replacing the handoff. End with a precise next action and a success criterion.

These lines wait in the session (`status: raw`) until consolidation. If Memory is unreachable or read-only, they stay there and the session keeps its `raw` status. The Inbox remains reserved for personal notes to sort.

## 4. Assess and consolidate

A proposal can be reviewed with three questions.

- In what future situation will this information change a decision or an action?
- What was observed or tested, and what is still an assumption?
- Does an existing note already cover the subject, possibly in other words?

If the information is a one-off, leave it in the session. If it completes a note, propose a change to that note. If two sources contradict each other, record the disagreement and the conditions of each before any validation.

### Where does a validated proposal go?

Categories `84`, `85` and `86` exist in every vault. A note specific to a company stays in its vault. A note that applies everywhere goes in Memory, without confidential details. When in doubt, keep it in the company.

| Destination | Criterion | Template |
|---|---|---|
| `60-69 - Log/64 - Decision Log` | A cross-company choice was made. Keep the rationale and the conditions for reconsidering it. | [[Template Decision]] |
| `80-89 - AI/84 - Lessons Learned` | An observation changes how to approach a future situation. | [[Template Lesson]] |
| `80-89 - AI/85 - Solutions` | A procedure solved a problem and its result was verified. | [[Template Solution]] |
| `80-89 - AI/86 - Rejected Approaches` | A rejected approach is likely to be proposed again. State why it was rejected and when to reassess it. | [[Template Rejected Approach]] |

A rejected alternative can stay in the decision that explains it. Create a separate note only if it is useful on its own. A technical decision specific to a company stays in `32 - Decisions` of its vault, or in the repository's ADR if it is limited to that project.

**Validation** — `memory-consolidate` rereads the `raw` sessions and the `draft` notes, then presents a numbered list. The vault owner accepts, corrects, merges or rejects each proposal. Accepted notes are created directly at their destination with `status: validated`. Nothing is written before that answer.

A memory proposal that is turned down does not automatically become a "Rejected Approach". That category documents a solution that was evaluated, then rejected.

## 5. Track validity

Notes in `84`, `85` and `86` have a `status` property. Decisions, sessions and handoffs keep their own life cycle.

| `status` value | When to use it | Read by default |
|---|---|---|
| `draft` | Note written but not yet approved, for example written by hand or when validation was not possible | No |
| `validated` | Information approved within a defined scope | Yes, if relevant and authorized |
| `needs-review` | Failure to reproduce, contradiction or major change of context | No: flag it as needing a new check |
| `superseded` | A new note replaces the previous one | Follow `superseded_by` to the new note |
| `archived` | No longer in active use: note moved to `93 - Notes` | No |

For each note, document its origin, its scope and the date it was last verified. For a technical solution, specify the version or environment tested, if known. Add a review date only if the information is likely to become obsolete.

When a decision changes, keep the old one with its reason and a link to the one that replaces it. When a solution stops working, set it to `needs-review` until it is tested again. An agent reports the problem and proposes the correction. Validation remains human.

## 6. Example — port conflict between Syncthing and VS Code

In a synchronization project, Syncthing could not open its local interface on port 8384. The TCP test succeeded. The process using that port was `Code.exe`. Removing the port forwarding in VS Code resolved the conflict.

| Step | Useful record |
|---|---|
| Session | Keep the symptoms, the process identified and the confirmed fix. |
| Handoff | If the setup work continues, state the next test. Remove the conflict from the active blockers. |
| Proposal | Write the line "[Solution] Identify the process using a local port on Windows" in the session. |
| Consolidation | After validation, file the procedure in `85 - Solutions`. |

The note can keep this read-only diagnostic command.

```powershell
Get-NetTCPConnection -LocalPort 8384 -State Listen |
    ForEach-Object { Get-Process -Id $_.OwningProcess }
```

**Lesson to remember** — A successful TCP test confirms that a process accepts the connection. Its identity still has to be checked. If the process is VS Code, look at the forwarded ports before changing the configuration of the expected service.

This observation fits in the Solution note. On its own, it justifies neither a second Lesson note nor a general rule against changing ports.

## 7. Archive or remove a memory

When a project ends, consolidate the lessons that are still useful and apply the rules of the original vault. Move inactive sessions and handoffs to `92 - AI` following [[Archiving Rules]]. Use `93 - Notes` for other inactive notes. Keep superseded decisions in place as long as active references depend on them.

**Archiving** removes a note from everyday reading while keeping its history. **Erasing** also requires examining the synced copies, the Git history and the backups. If a secret was saved, stop it from spreading, warn the owner and make revoking or rotating it the priority.

## 8. Check that a session can be resumed

- [ ] The session note separates verified facts from assumptions.
- [ ] The handoff identifies the next action and its success criterion.
- [ ] Cross-company proposals have been filtered and compared with existing notes.
- [ ] Decisions and solutions have a single reference source.
- [ ] Unvalidated or obsolete items are excluded from the context loaded by default.

These rules describe the behavior expected from agents. Applying them depends on the access granted and on the read and write mechanisms configured in each environment.
