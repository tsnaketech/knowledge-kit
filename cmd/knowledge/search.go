// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

package main

import (
	"cmp"
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"unicode"

	"golang.org/x/text/unicode/norm"
)

const excerptLength = 200

// Properties shown with a result: enough to judge whether it can be trusted.
var shown = []string{"type", "status", "project", "date", "updated", "superseded_by"}

type hit struct {
	vault   string
	note    note
	line    int
	excerpt string
	matched int // distinct words of the query found
	score   int
}

type results struct {
	hits       []hit    // best first, at most limit
	total      int      // matching notes, including those left out by the limit
	unreadable []string // files and folders
}

// filter limits a search to some notes. An empty field does not filter.
type filter struct {
	project string
	status  string
}

func (f filter) keeps(n note) bool {
	return (f.project == "" || n.has("project", f.project)) &&
		(f.status == "" || n.has("status", f.status))
}

// search finds the notes that contain at least one word of the query. Notes
// that contain more of its words come first, then those still in force.
func search(vaults []vault, query string, only filter, limit int) (results, error) {
	terms := words(query)
	slices.Sort(terms)
	terms = slices.Compact(terms)
	if len(terms) == 0 {
		return results{}, errors.New("the query contains no word to search for")
	}

	var found results
	for _, v := range vaults {
		paths, unreadable := v.notes()
		for _, path := range paths {
			text, err := os.ReadFile(filepath.Join(v.path, path))
			if err != nil {
				unreadable = append(unreadable, path)
				continue
			}
			n := parseNote(path, validText(text))
			if !only.keeps(n) {
				continue
			}
			if h, ok := matchNote(n, terms); ok {
				h.vault = v.name
				found.hits = append(found.hits, h)
			}
		}
		for _, path := range unreadable {
			found.unreadable = append(found.unreadable, filepath.Join(v.path, path))
		}
	}
	// Swapping a and b sorts from the highest to the lowest.
	slices.SortFunc(found.hits, func(a, b hit) int {
		return cmp.Or(
			cmp.Compare(b.matched, a.matched),
			compareBool(b.note.inForce(), a.note.inForce()),
			cmp.Compare(b.score, a.score),
			cmp.Compare(a.vault, b.vault),
			cmp.Compare(a.note.path, b.note.path),
		)
	})
	found.total = len(found.hits)
	found.hits = found.hits[:min(limit, found.total)]
	return found, nil
}

func matchNote(n note, terms []string) (hit, bool) {
	title := words(n.name() + " " + n.properties["aliases"])
	var properties []string
	for _, value := range n.properties {
		properties = append(properties, words(value)...)
	}

	inBody := make([]int, len(terms))
	best, bestFound := 0, 0 // the line with the most words of the query
	for i, line := range n.body {
		lineWords, found := words(line), 0
		for t, term := range terms {
			if c := count(lineWords, term); c > 0 {
				inBody[t] += c
				found++
			}
		}
		if found > bestFound {
			best, bestFound = i, found
		}
	}

	h := hit{note: n, line: 1}
	for t, term := range terms {
		points := 10*min(count(title, term), 1) +
			5*min(count(properties, term), 1) +
			// Capped, so that a long note does not win by repetition.
			min(inBody[t], 5)
		if points > 0 {
			h.matched++
		}
		h.score += points
	}
	if bestFound > 0 {
		h.line = n.bodyLine + best
		h.excerpt = excerpt(n.body[best], terms)
	}
	return h, h.matched > 0
}

// words splits a text into words, without case or accents.
func words(text string) []string {
	folded := strings.Map(func(r rune) rune {
		if unicode.IsMark(r) {
			return -1 // removed
		}
		return unicode.ToLower(r)
	}, norm.NFD.String(text)) // NFD separates a letter from its accent
	return strings.FieldsFunc(folded, func(r rune) bool {
		return !unicode.IsLetter(r) && !unicode.IsNumber(r)
	})
}

// count counts the words that start with term: "port" finds "ports", not "important".
func count(words []string, term string) int {
	total := 0
	for _, word := range words {
		if strings.HasPrefix(word, term) {
			total++
		}
	}
	return total
}

// excerpt cuts a long line around the first word that matches.
func excerpt(line string, terms []string) string {
	line = strings.TrimSpace(line)
	if len([]rune(line)) <= excerptLength {
		return line
	}
	parts := strings.Fields(line)
	first := slices.IndexFunc(parts, func(part string) bool {
		found := words(part)
		return slices.ContainsFunc(terms, func(term string) bool { return count(found, term) > 0 })
	})
	start := max(first-8, 0)
	cut := []rune(strings.Join(parts[start:], " "))
	suffix := ""
	if len(cut) > excerptLength {
		cut, suffix = cut[:excerptLength], "…"
	}
	prefix := ""
	if start > 0 {
		prefix = "…"
	}
	return prefix + string(cut) + suffix
}

// String shows the source, the properties and the excerpt of a result.
func (h hit) String() string {
	text := fmt.Sprintf("[%s] %s:%d", h.vault, h.note.path, h.line)
	var properties []string
	for _, key := range shown {
		if value := h.note.properties[key]; value != "" {
			properties = append(properties, key+": "+value)
		}
	}
	if len(properties) > 0 {
		text += "\n    " + strings.Join(properties, " · ")
	}
	if h.excerpt != "" {
		text += "\n    > " + h.excerpt
	}
	return text
}

// compareBool puts false before true.
func compareBool(a, b bool) int {
	switch {
	case a == b:
		return 0
	case b:
		return -1
	}
	return 1
}
