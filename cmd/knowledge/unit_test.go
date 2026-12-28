// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

package main

import (
	"path/filepath"
	"slices"
	"strings"
	"testing"
)

const fixtures = "testdata/home/knowledge"

func equal[T comparable](t *testing.T, got, want T) {
	t.Helper()
	if got != want {
		t.Errorf("got %v, want %v", got, want)
	}
}

func equalList(t *testing.T, got []string, want ...string) {
	t.Helper()
	if !slices.Equal(got, want) {
		t.Errorf("got %q, want %q", got, want)
	}
}

func allVaults(t *testing.T) []vault {
	t.Helper()
	vaults, err := listVaults(fixtures)
	if err != nil {
		t.Fatal(err)
	}
	return vaults
}

func memory(t *testing.T) vault {
	t.Helper()
	selected, err := selectVaults(allVaults(t), []string{"memory"})
	if err != nil || len(selected) != 1 {
		t.Fatal(selected, err)
	}
	return selected[0]
}

func TestRootFromInstructions(t *testing.T) {
	for text, want := range map[string]string{
		"# Me\nVault root on this machine: /srv/my notes\n":      "/srv/my notes",
		"Racine des coffres sur cette machine : `/srv/my notes`": "/srv/my notes",
		"Vault root on this machine: ~/notes":                    filepath.Join("/home/me", "notes"),
		`Vault root on this machine: C:\notes`:                   `C:\notes`,
		"Vault root on this machine:":                            "",
	} {
		equal(t, rootFromInstructions(text, "/home/me"), want)
	}
}

func TestVaultRoot(t *testing.T) {
	root, err := vaultRoot("", "testdata/home")
	if err != nil {
		t.Fatal(err)
	}
	equal(t, root, filepath.FromSlash(fixtures))
	if _, err := vaultRoot("testdata/nowhere", "testdata/home"); err == nil {
		t.Error("a missing explicit root must be an error")
	}
	if _, err := vaultRoot("", "testdata"); err == nil {
		t.Error("no root must be an error")
	}
}

func TestListAndSelectVaults(t *testing.T) {
	equalList(t, names(allVaults(t)), "Company A", "Company B", "Memory")
	equal(t, memory(t).name, "Memory")
	if _, err := selectVaults(allVaults(t), []string{"Nobody"}); err == nil {
		t.Error("an unknown vault must be an error")
	}
}

func TestNotesSkipsTemplatesConflictsAndHiddenFiles(t *testing.T) {
	notes, unreadable := memory(t).notes()
	for i := range notes {
		notes[i] = filepath.Base(notes[i])
	}
	equalList(t, notes,
		"DEC-0001 One vault per company.md",
		"Local port already in use.md",
		"Un seul coffre pour toutes les sociétés.md",
		"Old port notes.md",
	)
	equalList(t, unreadable)
}

func TestReadNoteStaysInTheVault(t *testing.T) {
	text, err := memory(t).readNote("80-89 - AI/85 - Solutions/Local port already in use.md")
	if err != nil || !strings.Contains(text, "Get-NetTCPConnection") {
		t.Error(text, err)
	}
	outside, _ := filepath.Abs(fixtures + "/Company A/AGENTS.md")
	for _, path := range []string{
		"../Company A/AGENTS.md", "80-89 - AI/../../Company A/AGENTS.md", outside,
		".obsidian/hidden.md", "80-89 - AI/../.obsidian/hidden.md", ".obsidian/app.json",
		"80-89 - AI", "nothing.md", "",
	} {
		if _, err := memory(t).readNote(path); err == nil {
			t.Errorf("%q must be refused", path)
		}
	}
}

func TestParseNote(t *testing.T) {
	n := parseNote("a/My note.md", "---\naliases:\n  - \"First\"\n  - Second\ntools: [docker, 'git']\nrepo: https://example.com\nlink: [[Note]]\nend:\n---\nBody\n")
	equal(t, n.name(), "My note")
	equal(t, n.properties["aliases"], "First, Second")
	equal(t, n.properties["tools"], "docker, git")
	equal(t, n.properties["repo"], "https://example.com")
	equal(t, n.properties["link"], "[[Note]]")
	equal(t, n.properties["end"], "")
	equalList(t, n.body, "Body")
	equal(t, n.bodyLine, 10)

	// Windows line endings and byte order mark.
	n = parseNote("a.md", "\uFEFF---\r\nstatus: draft\r\n---\r\nBody\r\n")
	equalList(t, n.body, "Body")
	equal(t, n.inForce(), false)

	// Without closed properties, everything is body.
	for _, text := range []string{"", "Just text", "---\nstatus: draft"} {
		n = parseNote("a.md", text)
		equal(t, strings.Join(n.body, "\n"), text)
		equal(t, len(n.properties), 0)
	}
	// Nothing after the properties.
	equal(t, len(parseNote("a.md", "---\nstatus: draft\n---").body), 0)
}

func TestSearchOrder(t *testing.T) {
	find := func(query string) []string {
		found, err := search(allVaults(t), query, filter{}, 10)
		if err != nil {
			t.Fatal(err)
		}
		var list []string
		for _, h := range found.hits {
			list = append(list, h.note.name())
		}
		return list
	}
	for _, query := range []string{"sociétés", "SOCIETES", "socie\u0301te\u0301s"} {
		equalList(t, find(query), "Un seul coffre pour toutes les sociétés")
	}
	// Archived notes come after those in force.
	equalList(t, find("port"), "Local port already in use", "Old port notes")
	// Notes with more words of the query come first.
	equal(t, find("billing port windows")[0], "Local port already in use")

	if _, err := search(nil, " ?! ", filter{}, 10); err == nil {
		t.Error("a query without words must be refused")
	}
}

func TestFilter(t *testing.T) {
	n := parseNote("a.md", "---\nproject: [Website, billing]\nstatus: draft\n---\n")
	for only, want := range map[filter]bool{
		{}:                                    true,
		{project: "website"}:                  true,
		{project: "billing", status: "DRAFT"}: true,
		{project: "bill"}:                     false,
		{project: "billing", status: "raw"}:   false,
	} {
		equal(t, only.keeps(n), want)
	}
	equal(t, filter{status: "draft"}.keeps(parseNote("a.md", "draft")), false)
}

func TestMatchesTheStartOfWordsOnly(t *testing.T) {
	equal(t, count(words("ports, important"), "port"), 1)
}

func TestTitleCountsMoreThanBody(t *testing.T) {
	inTitle, _ := matchNote(parseNote("Port.md", "text"), []string{"port"})
	inBody, _ := matchNote(parseNote("Other.md", strings.Repeat("port ", 100)), []string{"port"})
	if inTitle.score <= inBody.score {
		t.Errorf("title %d, body %d", inTitle.score, inBody.score)
	}
}

func TestExcerptIsCutAroundTheMatch(t *testing.T) {
	line := strings.Repeat("before ", 60) + "needle " + strings.Repeat("after ", 60)
	cut := excerpt(line, []string{"needle"})
	if !strings.HasPrefix(cut, "…") || !strings.HasSuffix(cut, "…") || !strings.Contains(cut, "needle") ||
		len([]rune(cut)) > excerptLength+2 {
		t.Error(cut)
	}
}
