# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

"""Run with: python3 -m unittest discover bench"""

import contextlib
import io
import json
import tempfile
import types
import unittest
from pathlib import Path

import measure


def bash(id, command):
    return {"type": "assistant", "message": {"content": [
        {"type": "tool_use", "id": id, "name": "Bash", "input": {"command": command, "description": id}}]}}


def edit(id, path):
    return {"type": "assistant", "message": {"content": [
        {"type": "tool_use", "id": id, "name": "Edit", "input": {"file_path": path}}]}}


def result(id, text, is_error=False):
    return {"type": "user", "message": {"content": [
        {"type": "tool_result", "tool_use_id": id, "content": text, "is_error": is_error}]}}


def human(**more):
    return {"type": "user", "origin": {"kind": "human"}, "message": {"content": "text"}, **more}


class Corrections(unittest.TestCase):
    def test_counts_failures_followed_by_a_change(self):
        entries = [
            bash("before", "python3 bench/contract/x.py kgo"), result("before", "FAILED (failures=9)", True),
            edit("e1", "cmd/knowledge/main.go"),
            bash("first", "go test ./... | tail"), result("first", "--- FAIL: TestX"),
            bash("look", "cat main.go"), result("look", "FAIL"),
            edit("e2", "cmd/knowledge/main.go"),
            bash("second", "go vet ./..."), result("second", "", True),
            bash("fix and retry", "sed -i s/a/b/ cmd/knowledge/main.go && go test ./..."), result("fix and retry", "ok  \tx\t0.1s"),
        ]
        self.assertEqual(measure.corrections(entries), ["first", "second"])

    def test_sees_files_written_from_the_shell(self):
        write = "w src/lib.rs <<'EOF'\npub mod cli;\nEOF\ncargo test"
        entries = [bash("first", write), result("first", "error[E0107]: x"), bash("second", write), result("second", "ok")]
        self.assertEqual(measure.corrections(entries), ["first"])

    def test_ignores_other_failures(self):
        entries = [
            edit("e1", "src/main.rs"),
            bash("grep", "grep nothing src"), result("grep", "", True),
            edit("e2", "src/main.rs"),
            bash("pass", "cargo test"), result("pass", "test a_missing_root_is_an_error ... ok\ntest result: ok. 7 passed; 0 failed"),
            edit("e3", "src/main.rs"),
            bash("last", "cargo test"), result("last", "error[E0308]: mismatched types"),
            edit("notes", "README.md"),
        ]
        self.assertEqual(measure.corrections(entries), [])

    def test_recognizes_compiler_errors(self):
        for text in ("error[E0308]: mismatched types", "error: unused variable", "./main.go:3:2: undefined: x",
                     "test result: FAILED. 1 passed", "FAIL\tpackage [build failed]"):
            self.assertTrue(measure.FAILED_OUTPUT.search("Compiling\n" + text), text)


class Interventions(unittest.TestCase):
    def test_counts_what_comes_after_the_request(self):
        entries = [
            human(), human(isMeta=True), result("a", "text"),
            {"type": "user", "origin": {"kind": "task-notification"}, "promptSource": "system"},
            {"type": "attachment", "attachment": {"type": "queued_command", "origin": {"kind": "human"}}},
            {"type": "attachment", "attachment": {"type": "queued_command", "origin": {"kind": "task-notification"}}},
            {"type": "assistant", "message": {"content": [{"type": "tool_use", "id": "q", "name": "AskUserQuestion", "input": {}}]}},
        ]
        self.assertEqual(measure.interventions(entries), 2)

    def test_an_unattended_session_has_none(self):
        self.assertEqual(measure.interventions([{"type": "user", "promptSource": "sdk"}]), 0)


class Usage(unittest.TestCase):
    def test_uses_the_last_total_and_adds_the_models(self):
        model = {"inputTokens": 1, "outputTokens": 2, "cacheCreationInputTokens": 3, "cacheReadInputTokens": 4}
        total = {"type": "cost-state", "totalCostUSD": 0.5, "totalAPIDuration": 1500, "totalToolDuration": 500,
                 "modelUsage": {"b": model, "a": model}}
        self.assertEqual(measure.usage([{**total, "totalCostUSD": 0.1}, total]), {
            "models": ["a", "b"], "cost_usd": 0.5, "agent_seconds": 2,
            "tokens": {"input": 2, "output": 4, "cache_write": 6, "cache_read": 8}})

    def test_an_open_session_is_refused(self):
        with self.assertRaises(SystemExit):
            measure.usage([human()])


class Report(unittest.TestCase):
    def test_failed_trials_count_in_the_cost(self):
        trial = {"feature": "01-x", "language": "go", "models": ["m"], "cost_usd": 1.0, "agent_seconds": 60,
                 "tokens": {"input": 1, "output": 1500}, "corrections": 1, "interventions": 0, "validated": True,
                 "lines": {"added": 10, "removed": 0}, "dependencies_before": {"total": 10}, "dependencies_after": {"total": 12},
                 "review_defects": None, "review_minutes": None, "review_clarity": None}
        with tempfile.TemporaryDirectory() as folder:
            for number, change in enumerate([{}, {"validated": False, "review_defects": 2, "corrections": 2}]):
                Path(folder, f"{number}.json").write_text(json.dumps({**trial, **change}))
            text = io.StringIO()
            with contextlib.redirect_stdout(text):
                measure.report(types.SimpleNamespace(results=Path(folder)))
        for row in ("| Validated | 1/2 |", "| Cost per validated trial ($) | 2.00 |", "| Output tokens | 1,500 |",
                    "| Corrections | 1.5 |", "| Dependencies added | 2 |", "| Defects found in review | 2 (1/2 filled in) |",
                    "| Clarity (1 to 5) | ? |"):
            self.assertIn(row, text.getvalue())


if __name__ == "__main__":
    unittest.main()
