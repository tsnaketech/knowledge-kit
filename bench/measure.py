#!/usr/bin/env python3
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

"""Measures one trial of a feature, and compares the trials. See README.md.

  measure.py record TRANSCRIPT --tree DIR --base COMMIT --feature NAME --language go|rust --trial N
  measure.py report

Only numbers and model names are written to the results, never the text of a
transcript: this repository is public.
"""

import argparse
import collections
import io
import json
import re
import statistics
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

BENCH = Path(__file__).resolve().parent

SOURCES = {"go": ["cmd", "go.mod"], "rust": ["crates", "Cargo.toml"]}
BUILD = {
    "go": ["go", "build", "-o", "{binary}", "./cmd/knowledge"],
    "rust": ["cargo", "build", "--quiet"],
}
CHECKS = {
    "go": [["go", "vet", "./..."], ["go", "test", "-count=1", "./..."]],
    "rust": [
        ["cargo", "fmt", "--check"],
        ["cargo", "clippy", "--quiet", "--all-targets", "--", "-D", "warnings"],
        ["cargo", "test", "--quiet"],
    ],
}

CHECK_COMMAND = re.compile(r"\bgo (build|run|test|vet)\b|\bcargo (build|check|clippy|run|test)\b|bench/contract/")
# The exit code is not enough: agents often pipe the output through tail or grep.
FAILED_OUTPUT = re.compile(
    r"^(--- FAIL|FAIL\b|FAILED|error(\[E\d+\])?:|test result: FAILED|(vet: )?\S+\.go:\d+:\d+: )", re.MULTILINE
)
SOURCE_FILE = re.compile(r"\.(go|rs)\b")
SHELL_WRITE = re.compile(r"<<|>\s*[\"']?[\w./$-]+\.(go|rs)\b|\bsed -i|\bperl -\w*i|\.write\(|write_text\(|\bgit apply\b|\bpatch\b")


# --- Transcript

def read_transcript(path):
    entries = []
    for line in Path(path).read_text(encoding="utf-8", errors="replace").splitlines():
        try:
            entries.append(json.loads(line))
        except json.JSONDecodeError:
            continue  # a line cut short when the program was killed
    return entries


def usage(entries):
    """Tokens, cost and time, from the total Claude Code writes when a session ends."""
    totals = [entry for entry in entries if entry.get("type") == "cost-state"]
    if not totals:
        sys.exit("no cost in this transcript: end the session first, then try again")
    total = totals[-1]
    if total.get("hasUnknownModelCost"):
        sys.exit("Claude Code does not know the price of a model used in this session")
    models = total["modelUsage"]
    tokens = {
        name: sum(model[key] for model in models.values())
        for name, key in [
            ("input", "inputTokens"),
            ("output", "outputTokens"),
            ("cache_write", "cacheCreationInputTokens"),
            ("cache_read", "cacheReadInputTokens"),
        ]
    }
    return {
        "models": sorted(models),
        "tokens": tokens,
        "cost_usd": round(total["totalCostUSD"], 4),
        # Without the time spent waiting for the user.
        "agent_seconds": round((total["totalAPIDuration"] + total["totalToolDuration"]) / 1000),
    }


def content(entry):
    parts = (entry.get("message") or {}).get("content")
    return parts if isinstance(parts, list) else []


def interventions(entries):
    """Messages from the user after the first one, and answers to the agent's questions."""
    messages = questions = 0
    for entry in entries:
        attachment = entry.get("attachment") or {}
        if entry.get("type") == "user" and not entry.get("isMeta"):
            human = (entry.get("origin") or {}).get("kind") == "human"
            messages += human or entry.get("promptSource") == "sdk"
        elif attachment.get("type") == "queued_command":  # sent while the agent was working
            messages += (attachment.get("origin") or {}).get("kind") == "human"
        if entry.get("type") == "assistant":
            questions += sum(part.get("name") == "AskUserQuestion" for part in content(entry))
    return max(messages - 1, 0) + questions


def corrections(entries):
    """Failed checks that the agent followed with another change of the code.

    Failures before the first change are not counted: they are the shared tests
    of a feature that does not exist yet. Returns the description of each one.
    """
    checks, found, changed, failure, seen = {}, [], False, None, set()
    for entry in entries:
        for part in content(entry):
            if part.get("type") == "tool_use" and part["id"] not in seen:
                seen.add(part["id"])
                command = part["input"].get("command", "") if part["name"] == "Bash" else ""
                if writes_code(part, command):
                    changed = True
                    if failure:
                        found.append(failure)
                        failure = None
                if CHECK_COMMAND.search(command):
                    checks[part["id"]] = part["input"].get("description") or command[:60]
            elif part.get("type") == "tool_result" and part.get("tool_use_id") in checks:
                description = checks.pop(part["tool_use_id"])
                failed = part.get("is_error") or FAILED_OUTPUT.search(result_text(part))
                failure = description if failed and changed else None
    return found


def writes_code(part, command):
    if part["name"] in ("Edit", "MultiEdit", "Write"):
        return bool(SOURCE_FILE.search(part["input"].get("file_path", "")))
    return bool(SOURCE_FILE.search(command) and SHELL_WRITE.search(command))


def result_text(part):
    text = part.get("content") or ""
    return text if isinstance(text, str) else "\n".join(piece.get("text", "") for piece in text)


# --- Code

def output(*command, cwd):
    return subprocess.run(command, cwd=cwd, check=True, capture_output=True, encoding="utf-8").stdout


def passes(command, cwd):
    done = subprocess.run(command, cwd=cwd, capture_output=True, encoding="utf-8", errors="replace")
    if done.returncode:
        print(f"FAILED: {' '.join(map(str, command))}\n{(done.stdout + done.stderr)[-2000:]}", file=sys.stderr)
    return done.returncode == 0


def validate(tree, language, feature):
    """Whether the shared tests and the version's own checks pass."""
    contract = BENCH / "contract" / (re.sub(r"^\d+-", "", feature).replace("-", "_") + ".py")
    if not contract.is_file():
        sys.exit(f"no shared tests for this feature: {contract}")
    with tempfile.TemporaryDirectory() as folder:
        binary = Path(folder, "knowledge") if language == "go" else Path(tree, "target/debug/knowledge")
        build = [part.format(binary=binary) for part in BUILD[language]]
        # The tests of this repository, not those of the tree: the agent may have changed them.
        if not passes(build, tree) or not passes([sys.executable, contract, binary], tree):
            return False
    if language == "go" and output("gofmt", "-l", "cmd", cwd=tree):
        print("FAILED: gofmt", file=sys.stderr)
        return False
    return all([passes(command, tree) for command in CHECKS[language]])


def dependencies(tree, language):
    if language == "go":
        direct = output("go", "list", "-m", "-f", "{{if not (or .Main .Indirect)}}{{.Path}}{{end}}", "all", cwd=tree)
        used = output("go", "list", "-deps", "-f", "{{with .Module}}{{if not .Main}}{{.Path}}{{end}}{{end}}", "./cmd/knowledge", cwd=tree)
        return {"direct": len(set(direct.split())), "total": len(set(used.split()))}

    def crates(*options):
        lines = output("cargo", "tree", "-p", "knowledge", "-e", "normal,build", "--prefix", "none", *options, cwd=tree)
        return len({" ".join(line.split()[:2]) for line in lines.splitlines() if line}) - 1  # without the program

    return {"direct": crates("--depth", "1"), "total": crates()}


def dependencies_before(tree, language, base):
    with tempfile.TemporaryDirectory() as folder:
        archive = subprocess.run(["git", "archive", base], cwd=tree, check=True, capture_output=True).stdout
        tarfile.open(fileobj=io.BytesIO(archive)).extractall(folder)
        return dependencies(folder, language)


def changed_lines(tree, language, base):
    """Lines added and removed since the base, tests included, committed or not."""
    added = removed = 0
    for line in output("git", "diff", "--numstat", base, "--", *SOURCES[language], cwd=tree).splitlines():
        plus, minus, _ = line.split("\t")
        if plus != "-":  # binary file
            added, removed = added + int(plus), removed + int(minus)
    for name in output("git", "ls-files", "-z", "--others", "--exclude-standard", "--", *SOURCES[language], cwd=tree).split("\0"):
        if name:
            added += len(Path(tree, name).read_bytes().splitlines())
    return {"added": added, "removed": removed}


# --- Commands

def record(args):
    entries = read_transcript(args.transcript)
    target = args.results / f"{args.feature}-{args.language}-{args.trial}.json"
    if target.exists():
        sys.exit(f"{target} exists already: choose another trial number")
    fixes = corrections(entries)
    result = {
        "feature": args.feature,
        "language": args.language,
        "trial": args.trial,
        **usage(entries),
        "corrections": len(fixes),
        "interventions": interventions(entries),
        "validated": validate(args.tree, args.language, args.feature),
        "lines": changed_lines(args.tree, args.language, args.base),
        "dependencies_before": dependencies_before(args.tree, args.language, args.base),
        "dependencies_after": dependencies(args.tree, args.language),
        # Filled in by hand after the review.
        "review_defects": None,
        "review_minutes": None,
        "review_clarity": None,
    }
    args.results.mkdir(parents=True, exist_ok=True)
    target.write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(result, indent=2))
    # Shown but not saved: this comes from the transcript.
    for fix in fixes:
        print(f"correction after: {fix}", file=sys.stderr)
    print(f"\nWritten to {target}. Check the corrections, then fill in the review_* values.", file=sys.stderr)


def report(args):
    groups = collections.defaultdict(list)
    for path in sorted(args.results.glob("*.json")):
        result = json.loads(path.read_text(encoding="utf-8"))
        groups[result["feature"], result["language"]].append(result)
    if not groups:
        sys.exit(f"no result in {args.results}")

    def median(trials, value):
        values = [value(trial) for trial in trials if value(trial) is not None]
        if not values:
            return "?"
        middle = statistics.median(values)
        text = f"{middle:,.0f}" if middle == int(middle) else f"{middle:,.1f}"
        return text if len(values) == len(trials) else f"{text} ({len(values)}/{len(trials)} filled in)"

    def cost(trials):
        # Failed trials are paid for too.
        validated = sum(trial["validated"] for trial in trials)
        return f"{sum(trial['cost_usd'] for trial in trials) / validated:.2f}" if validated else "none validated"

    rows = [
        ("Validated", lambda trials: f"{sum(trial['validated'] for trial in trials)}/{len(trials)}"),
        ("Cost per validated trial ($)", cost),
        ("Output tokens", lambda trials: median(trials, lambda trial: trial["tokens"]["output"])),
        ("All tokens", lambda trials: median(trials, lambda trial: sum(trial["tokens"].values()))),
        ("Agent time (s)", lambda trials: median(trials, lambda trial: trial["agent_seconds"])),
        ("Corrections", lambda trials: median(trials, lambda trial: trial["corrections"])),
        ("Interventions", lambda trials: median(trials, lambda trial: trial["interventions"])),
        ("Lines added", lambda trials: median(trials, lambda trial: trial["lines"]["added"])),
        ("Dependencies added", lambda trials: median(
            trials, lambda trial: trial["dependencies_after"]["total"] - trial["dependencies_before"]["total"])),
        ("Defects found in review", lambda trials: median(trials, lambda trial: trial["review_defects"])),
        ("Review time (min)", lambda trials: median(trials, lambda trial: trial["review_minutes"])),
        ("Clarity (1 to 5)", lambda trials: median(trials, lambda trial: trial["review_clarity"])),
    ]
    for feature in sorted({feature for feature, _ in groups}):
        languages = [language for language in SOURCES if (feature, language) in groups]
        print(f"## {feature}\n\n| Median | {' | '.join(languages)} |\n|---|{'---|' * len(languages)}")
        for name, value in rows:
            print(f"| {name} | {' | '.join(value(groups[feature, language]) for language in languages)} |")
        used = sorted({model for language in languages for trial in groups[feature, language] for model in trial["models"]})
        print(f"\nModels: {', '.join(used)}\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--results", type=Path, default=BENCH / "results")
    commands = parser.add_subparsers(dest="command", required=True)
    add = commands.add_parser("record", help="measure one trial")
    add.add_argument("transcript", type=Path)
    add.add_argument("--tree", type=Path, required=True, help="folder where the agent worked")
    add.add_argument("--feature", required=True, help="such as 01-search-filters")
    add.add_argument("--language", choices=SOURCES, required=True)
    add.add_argument("--trial", type=int, required=True)
    add.add_argument("--base", required=True, help="commit the agent started from")
    add.set_defaults(run=record)
    commands.add_parser("report", help="compare the trials").set_defaults(run=report)
    args = parser.parse_args()
    args.run(args)


if __name__ == "__main__":
    main()
