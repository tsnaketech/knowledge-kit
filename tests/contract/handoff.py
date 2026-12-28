#!/usr/bin/env python3
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

"""Tests of docs/features/02-handoff.md.

Usage: python3 tests/contract/handoff.py PATH_TO_BINARY
"""

import program

FOLDER = "80-89 - AI/83 - Handoffs"
WEBSITE = "---\ntype: handoff\nproject: website\n---\n## Next step\n\nÉcrire la page d'accueil.\n"
CONFLICT = "Handoff.sync-conflict-20260112-101010-ABCDEFG.md"


class Handoff(program.ProgramTest):
    NOTES = {
        f"Memory/{FOLDER}/83.01 - website/Handoff.md": WEBSITE,
        f"Memory/{FOLDER}/83.02 - shared/Handoff.md": "shared, in Memory",
        f"Memory/{FOLDER}/83.03 - synced/Handoff.md": "synced",
        f"Memory/{FOLDER}/83.03 - synced/{CONFLICT}": "other machine",
        f"Memory/{FOLDER}/83.04 - empty/Notes.md": "no handoff here",
        f"Memory/{FOLDER}/83.05 - twice/Handoff.md": "first",
        f"Memory/{FOLDER}/83.06 - twice/Handoff.md": "second",
        f"Memory/{FOLDER}/website-old/Handoff.md": "not a project folder",
        "Memory/90-99 - Archives/92 - AI/83.07 - archived/Handoff.md": "archived",
        f"Company/{FOLDER}/83.01 - billing/Handoff.md": "billing",
        f"Company/{FOLDER}/83.02 - shared/Handoff.md": "shared, in Company",
        f"Company/{FOLDER}/83.12 - billing - api/Handoff.md": "billing api",
        "private/Handoff.md": "zebra",
    }

    def assert_shown(self, text, vault, folder, note):
        self.assertEqual(text.rstrip("\n"), f"[{vault}] {FOLDER}/{folder}/Handoff.md\n\n{note}".rstrip("\n"))

    def test_shows_the_whole_note(self):
        code, stdout, stderr = self.run_program("handoff", "website")
        self.assertEqual((code, stderr), (0, ""))
        self.assert_shown(stdout, "Memory", "83.01 - website", WEBSITE)

    def test_looks_in_every_vault(self):
        code, stdout, _ = self.run_program("handoff", "billing")
        self.assertEqual(code, 0)
        self.assert_shown(stdout, "Company", "83.01 - billing", "billing")

    def test_compares_the_whole_key_ignoring_case(self):
        self.assert_shown(self.run_program("handoff", "BILLING")[1], "Company", "83.01 - billing", "billing")
        self.assert_shown(self.run_program("handoff", "billing - api")[1], "Company", "83.12 - billing - api", "billing api")

    def test_nothing_found(self):
        for key in ("bill", "api", "nobody", "empty", "archived", "website-old", "old", "01 - website", "../website", "*"):
            with self.subTest(key):
                code, stdout, stderr = self.run_program("handoff", key)
                self.assertEqual((code, stdout), (1, ""))
                self.assertTrue(stderr)

    def test_does_not_guess(self):
        for key, places in {
            "shared": (f"[Company] {FOLDER}/83.02 - shared/", f"[Memory] {FOLDER}/83.02 - shared/"),
            "twice": (f"[Memory] {FOLDER}/83.05 - twice/", f"[Memory] {FOLDER}/83.06 - twice/"),
        }.items():
            with self.subTest(key):
                code, stdout, stderr = self.run_program("handoff", key)
                self.assertEqual((code, stdout), (2, ""))
                for place in places:
                    self.assertIn(place, stderr)

    def test_vault_option(self):
        for args in (("shared", "--vault", "company"), ("--vault", "company", "shared")):
            code, stdout, _ = self.run_program("handoff", *args)
            self.assertEqual(code, 0)
            self.assert_shown(stdout, "Company", "83.02 - shared", "shared, in Company")
        self.assertEqual(self.run_program("handoff", "billing", "--vault", "Memory")[0], 1)
        self.assertEqual(self.run_program("handoff", "billing", "--vault", "Nobody")[0], 2)

    def test_warns_about_a_conflict_copy(self):
        code, stdout, stderr = self.run_program("handoff", "synced")
        self.assertEqual(code, 0)
        self.assert_shown(stdout, "Memory", "83.03 - synced", "synced")
        self.assertIn(CONFLICT, stderr)

    def test_wrong_usage(self):
        for args in ((), ("",), ("website", "billing"), ("website", "--unknown"), ("website", "--root", "/nowhere")):
            with self.subTest(args):
                self.assertEqual(self.run_program("handoff", *args)[:2], (2, ""))

    def test_links_do_not_lead_out_of_the_vault(self):
        folder = self.root / "Memory" / FOLDER
        file_link = folder / "83.08 - file-link" / "Handoff.md"
        folder_link = folder / "83.09 - folder-link"
        file_link.parent.mkdir()
        try:
            file_link.symlink_to(self.root / "private" / "Handoff.md")
            folder_link.symlink_to(self.root / "private", target_is_directory=True)
        except OSError as error:
            self.skipTest(f"links are not available: {error}")
        for key in ("file-link", "folder-link"):
            with self.subTest(key):
                code, stdout, stderr = self.run_program("handoff", key)
                self.assertNotEqual(code, 0)
                self.assertNotIn("zebra", stdout + stderr)
                self.assertNotIn("zebra", self.call_tool("handoff", {"project": key})[0])

    def test_mcp_looks_in_memory_by_default(self):
        for arguments in ({}, {"vault": None}, {"vault": ""}):
            text, is_error = self.call_tool("handoff", {"project": "shared", **arguments})
            self.assertFalse(is_error, text)
            self.assert_shown(text, "Memory", "83.02 - shared", "shared, in Memory")

    def test_mcp_looks_in_the_vault_named(self):
        text, is_error = self.call_tool("handoff", {"project": "shared", "vault": "company"})
        self.assertFalse(is_error, text)
        self.assert_shown(text, "Company", "83.02 - shared", "shared, in Company")

    def test_mcp_nothing_found_names_the_vaults(self):
        text, is_error = self.call_tool("handoff", {"project": "billing"})
        self.assertFalse(is_error, text)
        self.assertRegex(text, r"(?s)Memory.*Company")
        self.assertNotIn("83.01", text)  # existing in another company is not revealed

    def test_mcp_names_a_conflict_copy(self):
        text, is_error = self.call_tool("handoff", {"project": "synced"})
        self.assertFalse(is_error, text)
        self.assertIn(CONFLICT, text)
        self.assertNotIn("other machine", text)

    def test_mcp_errors(self):
        for arguments, options in (
            ({"project": "twice"}, ()),
            ({"project": "website", "vault": "Nobody"}, ()),
            ({"project": ""}, ()),
            ({"project": "website", "vault": "Memory"}, ("--vault", "Company")),
        ):
            with self.subTest(arguments):
                text, is_error = self.call_tool("handoff", arguments, options)
                self.assertTrue(is_error, text)
                self.assertNotIn("Écrire", text)


if __name__ == "__main__":
    program.main(__doc__)
