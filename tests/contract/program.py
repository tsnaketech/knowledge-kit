# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

"""Runs the program on throwaway vaults, for the tests of this folder."""

import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


class ProgramTest(unittest.TestCase):
    BINARY = ""
    NOTES = {}  # path under the vault root: text

    @classmethod
    def setUpClass(cls):
        folder = tempfile.TemporaryDirectory()
        cls.addClassCleanup(folder.cleanup)
        cls.root = Path(folder.name, "knowledge")
        for name, text in cls.NOTES.items():
            path = cls.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        cls.env = {**os.environ, "HOME": folder.name, "USERPROFILE": folder.name}

    def run_program(self, *args):
        """Returns the exit code, standard output and standard error."""
        done = subprocess.run([self.BINARY, *args], env=self.env, capture_output=True, encoding="utf-8", timeout=10)
        return done.returncode, done.stdout, done.stderr

    def call_tool(self, tool, arguments, options=()):
        """Calls an MCP tool on a new server. Returns its text, and whether it is an error."""
        with subprocess.Popen(
            [self.BINARY, "mcp", *options], env=self.env, encoding="utf-8",
            stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
        ) as server:
            def send(**message):
                server.stdin.write(json.dumps({"jsonrpc": "2.0", **message}) + "\n")
                server.stdin.flush()

            def reply():
                message = json.loads(server.stdout.readline())
                self.assertIn("result", message)
                return message["result"]

            send(id=0, method="initialize", params={
                "protocolVersion": "2025-06-18", "capabilities": {},
                "clientInfo": {"name": "contract", "version": "0"}})
            reply()
            send(method="notifications/initialized")
            send(id=1, method="tools/call", params={"name": tool, "arguments": arguments})
            result = reply()
            return result["content"][0]["text"], bool(result.get("isError"))


def main(usage):
    if len(sys.argv) < 2:
        sys.exit(usage)
    ProgramTest.BINARY = str(Path(sys.argv.pop(1)).resolve())
    unittest.main()
