// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

package main

import (
	"path"
	"slices"
	"strings"
)

type note struct {
	path string // relative to the vault, slash-separated
	// Top-level properties. A list becomes one string: "a, b".
	properties map[string]string
	body       []string // lines
	bodyLine   int      // line of the file where the body starts, counted from 1
}

func parseNote(path, text string) note {
	text = strings.TrimPrefix(text, "\uFEFF")
	text = strings.ReplaceAll(text, "\r\n", "\n")
	lines := strings.Split(strings.TrimSuffix(text, "\n"), "\n")

	isFence := func(line string) bool { return strings.TrimRight(line, " \t") == "---" }
	if isFence(lines[0]) {
		if end := slices.IndexFunc(lines[1:], isFence); end >= 0 {
			// end counts from the second line, so the body starts at end+2.
			return note{path, parseProperties(lines[1 : end+1]), lines[end+2:], end + 3}
		}
	}
	return note{path, nil, lines, 1}
}

func (n note) name() string {
	return strings.TrimSuffix(path.Base(n.path), ".md")
}

// inForce is false for what no longer applies, or was never approved.
func (n note) inForce() bool {
	switch n.properties["status"] {
	case "superseded", "deprecated", "archived", "draft":
		return false
	}
	return !strings.HasPrefix(n.path, "90-99 - Archives/")
}

// has reports whether a property is this value, or a list that contains it, ignoring case.
func (n note) has(key, value string) bool {
	return slices.ContainsFunc(strings.Split(n.properties[key], ", "), func(item string) bool {
		return strings.EqualFold(item, value)
	})
}

// shortcut: only top-level "key: value" and simple lists, use a YAML package if nested properties matter.
func parseProperties(lines []string) map[string]string {
	properties := map[string]string{}
	key := ""
	for _, line := range lines {
		if item, isItem := strings.CutPrefix(strings.TrimLeft(line, " \t"), "- "); isItem {
			if key == "" {
				continue
			}
			if properties[key] != "" {
				properties[key] += ", "
			}
			properties[key] += unquote(item)
		} else if name, value, found := strings.Cut(line, ":"); found && !strings.HasPrefix(line, " ") && !strings.HasPrefix(line, "\t") {
			key = strings.TrimSpace(name)
			properties[key] = parseValue(strings.TrimSpace(value))
		}
	}
	return properties
}

func parseValue(value string) string {
	// "[[Note]]" is a link, not a list.
	if !strings.HasPrefix(value, "[") || strings.HasPrefix(value, "[[") || !strings.HasSuffix(value, "]") {
		return unquote(value)
	}
	items := strings.Split(value[1:len(value)-1], ",")
	for i := range items {
		items[i] = unquote(items[i])
	}
	return strings.Join(items, ", ")
}

func unquote(value string) string {
	return strings.Trim(strings.TrimSpace(value), `"'`)
}
