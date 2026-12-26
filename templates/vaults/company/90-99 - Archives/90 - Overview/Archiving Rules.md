# Archiving Rules

Archiving rules for this vault.

## What to archive

- A finished or abandoned project: its `7x.xx` folder moves to `91 - Projects`.
- The sessions and handoff of that project: its `82.xx` and `83.xx` folders move to `92 - AI`.
- A single note that has become inactive: it moves to `93 - Notes`, with the `archived_from` property (for example `14 - Market Research`).

Archive what is inactive, not what is old.

## What is never archived

- ADRs (`32`) and DECs (`64`): they stay in place and change to `status: superseded`, with a link to the decision that replaces them.
- Meetings, journal and reviews (`60-69`): they are already history.

## How

1. Set the `Project.md` note to `status: done` or `cancelled` and fill in `end`.
2. Move the whole folder from within Obsidian, without renaming it: it keeps its number, which is never reused.
3. Check that the "Automatically update internal links" option is on (Settings → Files and links): Obsidian then fixes the links. Aliases keep working.
