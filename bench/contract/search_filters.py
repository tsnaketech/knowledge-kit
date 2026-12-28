#!/usr/bin/env python3
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

"""Tests of features/01-search-filters.md, for any version of the program.

Usage: python3 bench/contract/search_filters.py PATH_TO_BINARY
"""

import json
import os
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

BINARY = ""
NOTES = {
    "Memory/80-89 - AI/one.md": "---\nstatus: validated\nproject: billing\n---\nneedle needle",
    "Memory/80-89 - AI/two.md": "---\nstatus: draft\nproject: billing\n---\nneedle",
    "Memory/80-89 - AI/list.md": "---\nstatus: validated\nproject:\n  - Website\n  - billing\n---\nneedle",
    "Memory/80-89 - AI/longer.md": "---\nstatus: validated\nproject: billing-api\n---\nneedle",
    "Memory/80-89 - AI/none.md": "needle about billing, validated",
    "Company/80-89 - AI/company.md": "---\nstatus: validated\nproject: billing\n---\nneedle",
}


class SearchFilters(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        folder = tempfile.TemporaryDirectory()
        cls.addClassCleanup(folder.cleanup)
        for name, text in NOTES.items():
            path = Path(folder.name, "knowledge", name)
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        cls.env = {**os.environ, "HOME": folder.name, "USERPROFILE": folder.name}

    def search(self, *options, vault="Memory"):
        """Returns the exit code, the names of the notes found, and the messages."""
        done = subprocess.run(
            [BINARY, "search", "needle", "--vault", vault, *options],
            env=self.env, capture_output=True, encoding="utf-8", timeout=10,
        )
        return done.returncode, found(done.stdout), done.stderr

    def call(self, **arguments):
        """Calls the MCP search tool and returns its text."""
        with subprocess.Popen(
            [BINARY, "mcp"], env=self.env, encoding="utf-8",
            stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
        ) as server:
            def send(**message):
                server.stdin.write(json.dumps({"jsonrpc": "2.0", **message}) + "\n")
                server.stdin.flush()

            def reply():
                return json.loads(server.stdout.readline())["result"]

            send(id=0, method="initialize", params={
                "protocolVersion": "2025-06-18", "capabilities": {},
                "clientInfo": {"name": "contract", "version": "0"}})
            reply()
            send(method="notifications/initialized")
            send(id=1, method="tools/call", params={"name": "search", "arguments": {"query": "needle", **arguments}})
            result = reply()
            self.assertFalse(result.get("isError"), result)
            return result["content"][0]["text"]

    def test_project(self):
        self.assertEqual(self.search("--project", "billing")[:2], (0, ["list", "one", "two"]))

    def test_status(self):
        self.assertEqual(self.search("--status", "validated")[:2], (0, ["list", "longer", "one"]))

    def test_both(self):
        self.assertEqual(self.search("--project", "billing", "--status", "draft")[:2], (0, ["two"]))

    def test_ignores_case(self):
        self.assertEqual(self.search("--project", "WEBSITE", "--status", "Validated")[:2], (0, ["list"]))

    def test_whole_value(self):
        self.assertEqual(self.search("--project", "bill")[:2], (1, []))

    def test_empty_value_is_an_error(self):
        self.assertEqual(self.search("--project", "")[:2], (2, []))
        self.assertEqual(self.search("--status", "")[:2], (2, []))

    def test_missing_value_is_an_error(self):
        for option in ("--project", "--status", "--vault", "--root"):
            with self.subTest(option):
                self.assertEqual(self.search(option, "--limit", "5")[:2], (2, []))

    def test_words_are_required(self):
        done = subprocess.run([BINARY, "search", "--project", "billing"], env=self.env, capture_output=True, timeout=10)
        self.assertEqual(done.returncode, 2)

    def test_limit_counts_filtered_notes(self):
        code, names, messages = self.search("--project", "billing", "--limit", "1")
        self.assertEqual((code, names), (0, ["one"]))
        self.assertIn("1 of 3 results", messages)

    def test_no_filter(self):
        self.assertEqual(len(self.search()[1]), 5)

    def test_mcp(self):
        text = self.call(project="Billing", status="validated")
        self.assertEqual(found(text), ["list", "one"])
        self.assertIn("2 of 2 results. Searched: Memory.", text)

    def test_mcp_company(self):
        self.assertEqual(found(self.call(project="billing", vault="Company")), ["company", "list", "one", "two"])

    def test_mcp_without_filter(self):
        for value in (None, ""):
            self.assertEqual(len(found(self.call(project=value, status=value))), 5)


def found(text):
    return sorted(re.findall(r"^\[.+?\] .*/(.+)\.md:\d+$", text, re.MULTILINE))


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    BINARY = str(Path(sys.argv.pop(1)).resolve())
    unittest.main()
