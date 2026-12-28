# 02 - Project handoff

Show where a project stands with one command. Do it with its tests and its documentation.

The handoff of a project is the file `80-89 - AI/83 - Handoffs/83.NN - KEY/Handoff.md` of a vault, where `NN` is any number and `KEY` is the project key.

## Command line

- `knowledge handoff KEY` prints a line with the vault and the path, an empty line, then the whole note, unchanged:

  ```
  [Company A] 80-89 - AI/83 - Handoffs/83.01 - billing/Handoff.md

  ---
  type: handoff
  ...
  ```

- The whole key is compared, ignoring case: `bill` does not match `billing`, and `api` does not match `billing - api`.
- It looks in every vault, or only in those named with `--vault`. `--root` works as it does for `search`.
- Nothing found: a message, and exit code 1. A project folder without `Handoff.md` counts as nothing found.
- Several handoffs found: do not guess. Name each of them with its vault and path in the error message, print nothing on standard output, and exit with 2.
- If the project folder also holds a `*.sync-conflict-*` copy of the handoff, print the handoff as usual, and name the copy in a warning on standard error.
- A missing, empty or second `KEY` is an error: exit code 2.
- As everywhere in the program, a link never leads out of a vault.

## MCP

- A new read-only tool, `handoff`, takes `project` (required) and `vault` (optional).
- It looks in one vault only: the one named, or `Memory`. `null` or an empty text means `Memory`. The limits set with `knowledge mcp --vault` apply.
- It returns the same text as the command line. A conflict copy is named in that text, since the agent does not see standard error.
- Nothing found is not an error: the text names the vault that was searched, then those that were not, so that the agent can ask for the right one.
- Several handoffs found, an unknown vault or an empty `project` is an error of the tool.

## Done when

- `python3 tests/contract/handoff.py PATH_TO_BINARY` passes.
- The Rust tests and lints pass.
