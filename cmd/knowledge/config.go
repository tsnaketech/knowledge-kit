// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

package main

import (
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"strings"
)

// Same files and same wording as the memory-* skills.
var (
	instructionFiles = []string{".claude/CLAUDE.md", ".codex/AGENTS.md"}
	markers          = []string{"Vault root on this machine", "Racine des coffres sur cette machine"}
)

// vaultRoot finds the folder that holds the vaults: the explicit one, then the
// one written in the global instructions, then "knowledge" in the home folder.
func vaultRoot(explicit, home string) (string, error) {
	root := explicit
	for _, file := range instructionFiles {
		if root != "" {
			break
		}
		// A missing file is normal: not everyone uses both agents.
		if text, err := os.ReadFile(filepath.Join(home, file)); err == nil {
			root = rootFromInstructions(string(text), home)
		}
	}
	if root != "" {
		// A configured root is never replaced by another folder.
		if !isDir(root) {
			return "", fmt.Errorf("the vault root does not exist: %s", root)
		}
		return root, nil
	}
	for _, name := range []string{"knowledge", "Knowledge"} {
		if candidate := filepath.Join(home, name); isDir(candidate) {
			return candidate, nil
		}
	}
	return "", errors.New(`vault root not found: use --root, or add "Vault root on this machine: /path" to ~/.claude/CLAUDE.md`)
}

// rootFromInstructions returns "" when the text names no root.
func rootFromInstructions(text, home string) string {
	for line := range strings.Lines(text) {
		for _, marker := range markers {
			_, after, found := strings.Cut(line, marker)
			if !found {
				continue
			}
			// Only the first colon separates: a Windows path contains another one.
			_, path, _ := strings.Cut(after, ":")
			path = strings.TrimSpace(strings.Trim(strings.TrimSpace(path), "`\"*"))
			if rest, inHome := strings.CutPrefix(path, "~/"); inHome {
				return filepath.Join(home, rest)
			}
			if path != "" {
				return path
			}
		}
	}
	return ""
}

func isDir(path string) bool {
	info, err := os.Stat(path)
	return err == nil && info.IsDir()
}
