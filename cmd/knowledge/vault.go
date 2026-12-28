// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

package main

import (
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"slices"
	"strings"
)

const (
	// globalVault is shared by every company.
	globalVault   = "Memory"
	emptyModel    = "Template"
	noteTemplates = "00-09 - System/02 - Templates"
)

type vault struct {
	name string
	path string
}

// listVaults lists the vaults directly under root, sorted by name.
func listVaults(root string) ([]vault, error) {
	entries, err := os.ReadDir(root)
	if err != nil {
		return nil, err
	}
	var vaults []vault
	for _, entry := range entries {
		name, path := entry.Name(), filepath.Join(root, entry.Name())
		if name != emptyModel && !strings.HasPrefix(name, ".") && isDir(filepath.Join(path, "80-89 - AI")) {
			vaults = append(vaults, vault{name, path})
		}
	}
	if len(vaults) == 0 {
		return nil, fmt.Errorf("no vault in %s", root)
	}
	return vaults, nil
}

// selectVaults keeps the vaults with these names, ignoring case. No name keeps them all.
func selectVaults(vaults []vault, wanted []string) ([]vault, error) {
	if len(wanted) == 0 {
		return vaults, nil
	}
	for _, name := range wanted {
		if !slices.ContainsFunc(vaults, func(v vault) bool { return strings.EqualFold(v.name, name) }) {
			return nil, fmt.Errorf("unknown vault %q; available: %s", name, strings.Join(names(vaults), ", "))
		}
	}
	var selected []vault
	for _, v := range vaults {
		if slices.ContainsFunc(wanted, func(name string) bool { return strings.EqualFold(v.name, name) }) {
			selected = append(selected, v)
		}
	}
	return selected, nil
}

func names(vaults []vault) []string {
	var list []string
	for _, v := range vaults {
		list = append(list, v.name)
	}
	return list
}

// notes lists the notes to search, as slash-separated paths relative to the
// vault, and the files and folders that could not be read.
func (v vault) notes() (notes, unreadable []string) {
	// WalkDir does not follow links, so a link never leads out of the vault.
	// The callback returns no other error than SkipDir, so WalkDir returns none.
	_ = fs.WalkDir(os.DirFS(v.path), ".", func(path string, entry fs.DirEntry, err error) error {
		switch {
		case err != nil:
			unreadable = append(unreadable, path)
		case path == ".":
		case entry.IsDir() && (isHidden(entry.Name()) || path == noteTemplates):
			return fs.SkipDir
		case entry.Type().IsRegular() && isSearchable(entry.Name()):
			notes = append(notes, path)
		}
		return nil
	})
	return notes, unreadable
}

// readNote reads one note. The path comes from an agent: it must stay in the vault.
func (v vault) readNote(path string) (string, error) {
	path = filepath.Clean(path)
	// This refuses ".." as well as hidden files.
	hidden := slices.ContainsFunc(strings.Split(filepath.ToSlash(path), "/"), isHidden)
	if hidden || filepath.Ext(path) != ".md" {
		return "", fmt.Errorf("no such note in this vault: %s", path)
	}
	// os.Root refuses absolute paths and links that lead out of the vault.
	root, err := os.OpenRoot(v.path)
	if err != nil {
		return "", err
	}
	defer root.Close()
	text, err := root.ReadFile(path)
	if err != nil {
		return "", fmt.Errorf("no such note in this vault: %w", err)
	}
	return validText(text), nil
}

// validText replaces invalid UTF-8, so that one bad byte does not hide a note.
func validText(text []byte) string {
	return strings.ToValidUTF8(string(text), "\uFFFD")
}

func isHidden(name string) bool {
	return strings.HasPrefix(name, ".")
}

func isSearchable(name string) bool {
	return strings.HasSuffix(name, ".md") && !isHidden(name) &&
		!strings.Contains(name, ".sync-conflict-") &&
		// A drawing is mostly compressed data.
		!strings.HasSuffix(name, ".excalidraw.md")
}
