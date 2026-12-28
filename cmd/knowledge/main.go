// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Command knowledge searches Obsidian vaults organized with Johnny.Decimal,
// from a terminal or for an AI agent over MCP.
package main

import (
	"errors"
	"flag"
	"fmt"
	"io"
	"os"
	"strings"
)

const version = "0.1.0"

const usage = `Search Obsidian vaults organized with Johnny.Decimal.

Usage:
  knowledge search [options] WORDS...   Search the notes, ignoring case and accents
  knowledge mcp [options]               Serve the notes to an AI agent over MCP

Options:
  --root PATH       Folder that holds the vaults
                    [default: the one in ~/.claude/CLAUDE.md, then ~/knowledge]
  --vault NAME      Use only this vault; repeat it for several [default: all]
  --version         Print the version

Options of search:
  --project KEY     Only the notes of this project
  --status STATUS   Only the notes with this status, such as validated
  -n, --limit N     Maximum number of results [default: 10]

Exit code: 0 on success, 1 when nothing is found, 2 on error.
`

// Exit codes.
const (
	success  = 0
	notFound = 1
	failure  = 2
)

func main() {
	code, err := run(os.Args[1:])
	if errors.Is(err, flag.ErrHelp) {
		fmt.Print(usage)
		os.Exit(success)
	}
	if err != nil {
		fmt.Fprintln(os.Stderr, "knowledge:", err)
		os.Exit(failure)
	}
	os.Exit(code)
}

func run(args []string) (int, error) {
	if len(args) == 0 {
		return failure, errors.New("missing command; see knowledge --help")
	}
	switch args[0] {
	case "search":
		return runSearch(args[1:])
	case "mcp":
		return runMCP(args[1:])
	case "--version", "-V":
		fmt.Println("knowledge", version)
		return success, nil
	case "--help", "-h", "help":
		return success, flag.ErrHelp
	}
	return failure, fmt.Errorf("unknown command %q; see knowledge --help", args[0])
}

// scope holds the options shared by both commands.
type scope struct {
	root   string
	vaults []string
}

func newFlags(name string, s *scope) *flag.FlagSet {
	flags := flag.NewFlagSet(name, flag.ContinueOnError)
	flags.SetOutput(io.Discard) // main prints the errors and the help
	flags.Func("root", "", text(&s.root))
	flags.Func("vault", "", func(value string) error {
		s.vaults = append(s.vaults, value)
		return checkValue(value)
	})
	return flags
}

// text stores the value of an option.
func text(target *string) func(string) error {
	return func(value string) error {
		*target = value
		return checkValue(value)
	}
}

// checkValue refuses what would silently change what is searched: an unset
// shell variable, or the next option, which the flag package takes as the value.
func checkValue(value string) error {
	if value == "" || strings.HasPrefix(value, "-") {
		return errors.New("missing value")
	}
	return nil
}

func (s scope) findRoot() (string, error) {
	home, err := os.UserHomeDir()
	if err != nil {
		return "", err
	}
	return vaultRoot(s.root, home)
}

func runSearch(args []string) (int, error) {
	var s scope
	flags := newFlags("search", &s)
	var only filter
	flags.Func("project", "", text(&only.project))
	flags.Func("status", "", text(&only.status))
	limit := flags.Uint("limit", 10, "")
	flags.UintVar(limit, "n", 10, "")
	query, err := parseMixed(flags, args)
	if err != nil {
		return failure, err
	}
	root, err := s.findRoot()
	if err != nil {
		return failure, err
	}
	vaults, err := listVaults(root)
	if err != nil {
		return failure, err
	}
	if vaults, err = selectVaults(vaults, s.vaults); err != nil {
		return failure, err
	}
	found, err := search(vaults, strings.Join(query, " "), only, int(min(*limit, 1<<30)))
	if err != nil {
		return failure, err
	}

	for _, path := range found.unreadable {
		fmt.Fprintln(os.Stderr, "knowledge: could not read", path)
	}
	for _, hit := range found.hits {
		fmt.Println(hit)
	}
	if found.total == 0 {
		fmt.Fprintln(os.Stderr, "No result.")
		return notFound, nil
	}
	if found.total > len(found.hits) {
		fmt.Fprintf(os.Stderr, "%d of %d results, use --limit to see more\n", len(found.hits), found.total)
	}
	return success, nil
}

func runMCP(args []string) (int, error) {
	var s scope
	extra, err := parseMixed(newFlags("mcp", &s), args)
	if err != nil {
		return failure, err
	}
	if len(extra) > 0 {
		return failure, fmt.Errorf("unexpected argument %q", extra[0])
	}
	root, err := s.findRoot()
	if err != nil {
		return failure, err
	}
	return success, serve(root, s.vaults)
}

// parseMixed accepts options after the words too: the flag package stops at
// the first word. It returns the words.
func parseMixed(flags *flag.FlagSet, args []string) ([]string, error) {
	var words []string
	for {
		if err := flags.Parse(args); err != nil {
			return nil, err
		}
		rest := flags.Args()
		if len(rest) == 0 {
			return words, nil
		}
		if read := len(args) - len(rest); read > 0 && args[read-1] == "--" {
			return append(words, rest...), nil
		}
		words = append(words, rest[0])
		args = rest[1:]
	}
}
