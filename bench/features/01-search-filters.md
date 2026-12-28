# 01 - Search filters

Limit a search to the notes of one project, or to one status. Do it in the version you are asked to change, with its tests and its documentation.

## Command line

- `knowledge search WORDS... --project KEY` keeps the notes whose `project` property is `KEY`.
- `knowledge search WORDS... --status STATUS` keeps the notes whose `status` property is `STATUS`.
- With both, a note must match both.
- The whole value is compared, ignoring case: `bill` does not match `billing`. If the property is a list, one matching item is enough.
- A note without the property does not match.
- An empty value (`--project ""`) is an error: exit code 2.
- A missing value (`--project --limit 5`) is an error too: the next option is never taken as the value.
- Words are still required. The filters change neither the order of the results nor the exit codes, and the "N of M results" message counts only the notes that match the filters.

## MCP

- The `search` tool takes two more optional parameters, `project` and `status`, with the same rules.
- `null` or an empty text means no filter.
- The filters do not widen the search: it still covers `Memory` only, unless the agent names a company.

## Done when

- `python3 bench/contract/search_filters.py PATH_TO_BINARY` passes.
- The version's own tests and lints pass.
