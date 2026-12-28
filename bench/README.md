# Go and Rust, compared

The same features are added to both versions of the program by an AI agent, and each trial is measured.

- `features/`: the requests, the same for both languages.
- `contract/`: shared tests. They run the program without knowing its language.
- `results/`: one file of figures per trial.
- `measure.py`: measures a trial and compares them. It needs Python 3.11, Go and Rust.

## Run a trial

1. Give the agent its own copy, at the commit where neither version has the feature. `a5e8b88` is the one before the first feature.

   ```bash
   git worktree add --detach ../trial-go-1 a5e8b88
   cp -r bench ../trial-go-1/
   ```

2. Start a new session in that folder, always with the same model and this request, then end it with `/exit`:

   > Do bench/features/01-search-filters.md in the Go version only. Do not commit.

3. Measure it, from this repository. The transcript is the newest `.jsonl` file of the matching folder in `~/.claude/projects`:

   ```bash
   python3 bench/measure.py record TRANSCRIPT.jsonl --tree ../trial-go-1 --base a5e8b88 \
     --feature 01-search-filters --language go --trial 1
   ```

4. Review the code without looking at the figures, then fill in the `review_*` values of the result file: confirmed defects, minutes spent, and clarity from 1 (lost) to 5 (all understood).

5. Compare with `python3 bench/measure.py report`.

Do three trials per language and alternate which one goes first. To measure how easily another agent changes the code, do the same with another Claude model on a later feature, and give that feature request its own number.

## How each figure is obtained

| Figure | Source |
|---|---|
| Tokens, cost, agent time | Total written by Claude Code when the session ends, subagents included. The time leaves out waiting for the user. |
| Validated | The shared tests, the version's own tests and its lints all pass |
| Cost per validated trial | Cost of all trials, failed ones too, divided by the number validated |
| Corrections | Failed builds, tests or lints that a change of the code followed. **An estimate**: `record` lists them, so check them and correct the file if needed. |
| Interventions | User messages after the request, and answers to the agent's questions |
| Dependencies | Direct ones, and all those used to build the program |
| Review values | Filled in by hand |

A result file never contains text from the transcript. Only Claude Code transcripts are supported.
