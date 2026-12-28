// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

package main

import (
	"errors"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"

	"github.com/modelcontextprotocol/go-sdk/mcp"
)

// The tests of this file run the real program, on the fake vaults only: the
// test binary starts itself again, and behaves as the program when this is set.
const asProgram = "KNOWLEDGE_TEST_AS_PROGRAM"

func TestMain(m *testing.M) {
	if os.Getenv(asProgram) != "" {
		main()
	}
	os.Exit(m.Run())
}

func program(t *testing.T, args ...string) *exec.Cmd {
	t.Helper()
	home, err := filepath.Abs("testdata/home")
	if err != nil {
		t.Fatal(err)
	}
	command := exec.Command(os.Args[0], args...)
	command.Env = append(os.Environ(), asProgram+"=1", "HOME="+home, "USERPROFILE="+home)
	return command
}

func runProgram(t *testing.T, args ...string) (code int, stdout, stderr string) {
	t.Helper()
	command := program(t, args...)
	var out, errs strings.Builder
	command.Stdout, command.Stderr = &out, &errs
	var exit *exec.ExitError
	if err := command.Run(); err != nil && !errors.As(err, &exit) {
		t.Fatal(err)
	}
	return command.ProcessState.ExitCode(), out.String(), errs.String()
}

func contains(t *testing.T, text string, parts ...string) {
	t.Helper()
	for _, part := range parts {
		if !strings.Contains(text, part) {
			t.Errorf("%q is missing from %q", part, text)
		}
	}
}

func lacks(t *testing.T, text, part string) {
	t.Helper()
	if strings.Contains(text, part) {
		t.Errorf("%q must not be in %q", part, text)
	}
}

func TestSearchPrintsSourceStatusAndExcerpt(t *testing.T) {
	code, stdout, _ := runProgram(t, "search", "port", "windows")
	equal(t, code, 0)
	want := "[Memory] 80-89 - AI/85 - Solutions/Local port already in use.md:9\n" +
		"    type: solution · status: validated · date: 2026-01-12\n" +
		"    > A service cannot open its port on Windows.\n"
	if !strings.HasPrefix(stdout, want) {
		t.Error(stdout)
	}
}

func TestSearchVaultOption(t *testing.T) {
	_, stdout, _ := runProgram(t, "search", "invoice")
	contains(t, stdout, "[Company A]", "[Company B]")
	// Options are accepted before and after the words.
	for _, args := range [][]string{
		{"search", "invoice", "--vault", "company a"},
		{"search", "--vault", "company a", "invoice"},
	} {
		_, stdout, _ = runProgram(t, args...)
		contains(t, stdout, "[Company A]")
		lacks(t, stdout, "[Company B]")
	}
}

func TestExitCodes(t *testing.T) {
	code, stdout, stderr := runProgram(t, "search", "port", "-n", "1")
	equal(t, code, 0)
	equal(t, strings.Count(stdout, "[Memory]"), 1)
	contains(t, stderr, "1 of 2 results")

	for _, test := range []struct {
		code int
		args []string
	}{
		{0, []string{"--help"}},
		{0, []string{"search", "--help"}},
		{0, []string{"--version"}},
		{1, []string{"search", "zebra"}},
		{1, []string{"search", "--", "--zebra"}},
		{2, nil},
		{2, []string{"search"}},
		{2, []string{"serach", "port"}},
		{2, []string{"search", "port", "--unknown"}},
		{2, []string{"search", "port", "--limit", "-1"}},
		{2, []string{"search", "port", "--root", "/nowhere"}},
		{2, []string{"search", "port", "--root", ""}},
		{2, []string{"search", "port", "--vault", "Nobody"}},
		{2, []string{"mcp", "extra"}},
	} {
		if code, _, stderr := runProgram(t, test.args...); code != test.code {
			t.Errorf("%q: got %d, want %d (%s)", test.args, code, test.code, stderr)
		}
	}
	_, _, stderr = runProgram(t, "search", "port", "--vault", "Nobody")
	contains(t, stderr, "available: Company A, Company B, Memory")
}

// connect starts the server and talks to it over standard input and output.
func connect(t *testing.T, args ...string) *mcp.ClientSession {
	t.Helper()
	client := mcp.NewClient(&mcp.Implementation{Name: "test", Version: "0"}, nil)
	session, err := client.Connect(t.Context(), &mcp.CommandTransport{Command: program(t, args...)}, nil)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() {
		// Fails if the program does not stop cleanly when its input closes.
		if err := session.Close(); err != nil {
			t.Error(err)
		}
	})
	return session
}

func call(t *testing.T, session *mcp.ClientSession, tool string, arguments map[string]any) (text string, isError bool) {
	t.Helper()
	result, err := session.CallTool(t.Context(), &mcp.CallToolParams{Name: tool, Arguments: arguments})
	if err != nil {
		t.Fatal(err)
	}
	return result.Content[0].(*mcp.TextContent).Text, result.IsError
}

func TestMCPSearchesACompanyOnlyWhenNamed(t *testing.T) {
	session := connect(t, "mcp")
	contains(t, session.InitializeResult().Instructions, "Vaults: Company A, Company B, Memory.")

	// An agent may send null for an optional parameter.
	for _, arguments := range []map[string]any{
		{"query": "invoice"},
		{"query": "invoice", "vault": nil, "limit": nil},
	} {
		text, _ := call(t, session, "search", arguments)
		equal(t, text, "0 of 0 results. Searched: Memory. Not searched: Company A, Company B.")
	}
	text, _ := call(t, session, "search", map[string]any{"query": "invoice", "vault": "Company A", "limit": 1000})
	contains(t, text, "project: billing", "Searched: Company A, Memory.")
	lacks(t, text, "[Company B]")
}

func TestMCPReadsNothingOutsideTheVault(t *testing.T) {
	session := connect(t, "mcp")
	text, _ := call(t, session, "read_note", map[string]any{"vault": "Company A", "path": "80-89 - AI/83 - Handoffs/83.01 - billing/Handoff.md"})
	contains(t, text, "Send the first invoice.")
	_, isError := call(t, session, "read_note", map[string]any{"vault": "Memory", "path": "../Company A/AGENTS.md"})
	equal(t, isError, true)
}

func TestMCPCanBeLimitedToSomeVaults(t *testing.T) {
	session := connect(t, "mcp", "--vault", "Company A")
	lacks(t, session.InitializeResult().Instructions, "Company B")
	_, isError := call(t, session, "search", map[string]any{"query": "invoice", "vault": "Company B"})
	equal(t, isError, true)
	_, isError = call(t, session, "read_note", map[string]any{"vault": "Company B", "path": "AGENTS.md"})
	equal(t, isError, true)
	text, _ := call(t, session, "search", map[string]any{"query": "invoice", "vault": "Company A"})
	contains(t, text, "[Company A]")
}

func TestLinksDoNotLeadOutOfAVault(t *testing.T) {
	root := t.TempDir()
	if err := os.MkdirAll(filepath.Join(root, "Memory/80-89 - AI"), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(root, "private.md"), []byte("zebra"), 0o644); err != nil {
		t.Fatal(err)
	}
	if err := os.Symlink(filepath.Join(root, "private.md"), filepath.Join(root, "Memory/link.md")); err != nil {
		t.Skip("links are not available:", err)
	}
	code, _, _ := runProgram(t, "search", "zebra", "--root", root)
	equal(t, code, 1)
	text, isError := call(t, connect(t, "mcp", "--root", root), "read_note", map[string]any{"vault": "Memory", "path": "link.md"})
	equal(t, isError, true)
	lacks(t, text, "zebra")
}
