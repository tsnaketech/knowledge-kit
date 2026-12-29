// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::{cmp::Reverse, fmt, path::PathBuf};

use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

use crate::{
    error::{Error, Result},
    note::Note,
    vault::{Vault, read_lossy},
};

const EXCERPT_LENGTH: usize = 200;
/// Properties shown with a result: enough to judge whether it can be trusted.
const SHOWN: [&str; 6] = [
    "type",
    "status",
    "project",
    "date",
    "updated",
    "superseded_by",
];

#[derive(Debug)]
pub struct Hit {
    pub vault: String,
    pub note: Note,
    pub line: usize,
    pub excerpt: String,
    rank: (usize, bool, usize),
}

#[derive(Debug)]
pub struct Results {
    /// Best first, at most `limit`.
    pub hits: Vec<Hit>,
    /// Number of matching notes, including those left out by the limit.
    pub total: usize,
    /// Files and folders that could not be read.
    pub unreadable: Vec<PathBuf>,
}

/// Limits a search to some notes. `None` does not filter.
#[derive(Debug, Default)]
pub struct Filter {
    pub project: Option<String>,
    pub status: Option<String>,
}

impl Filter {
    fn keeps(&self, note: &Note) -> bool {
        let matches =
            |key, wanted: &Option<String>| wanted.as_ref().is_none_or(|value| note.has(key, value));
        matches("project", &self.project) && matches("status", &self.status)
    }
}

/// Finds the notes that contain at least one word of the query. Notes that
/// contain more of its words come first, then those still in force.
pub fn search(vaults: &[Vault], query: &str, filter: &Filter, limit: usize) -> Result<Results> {
    let mut terms = words(query);
    terms.sort();
    terms.dedup();
    if terms.is_empty() {
        return Err(Error::EmptyQuery);
    }

    let (mut hits, mut unreadable) = (Vec::new(), Vec::new());
    for vault in vaults {
        let (paths, folders) = vault.notes();
        unreadable.extend(folders.into_iter().map(|folder| vault.path.join(folder)));
        for path in paths {
            let file = vault.path.join(&path);
            match read_lossy(&file) {
                Ok(text) => {
                    let note = Note::parse(path, &text);
                    if filter.keeps(&note) {
                        hits.extend(match_note(vault, note, &terms));
                    }
                }
                Err(_) => unreadable.push(file),
            }
        }
    }
    hits.sort_by(|a, b| {
        Reverse(a.rank)
            .cmp(&Reverse(b.rank))
            .then_with(|| (&a.vault, &a.note.path).cmp(&(&b.vault, &b.note.path)))
    });
    let total = hits.len();
    hits.truncate(limit);
    Ok(Results {
        hits,
        total,
        unreadable,
    })
}

fn match_note(vault: &Vault, note: Note, terms: &[String]) -> Option<Hit> {
    let title = words(&format!(
        "{} {}",
        note.name(),
        note.property("aliases").unwrap_or_default()
    ));
    let properties: Vec<String> = note.properties.values().flat_map(|v| words(v)).collect();
    let body: Vec<Vec<String>> = note.body.lines().map(words).collect();

    let (mut matched, mut score) = (0, 0);
    for term in terms {
        let in_body = body.iter().map(|line| count(line, term)).sum::<usize>();
        let points = 10 * count(&title, term).min(1)
            + 5 * count(&properties, term).min(1)
            // Capped, so that a long note does not win by repetition.
            + in_body.min(5);
        matched += usize::from(points > 0);
        score += points;
    }
    if matched == 0 {
        return None;
    }

    // The line with the most words of the query; the first one if several tie.
    let (index, found) = body
        .iter()
        .map(|line| terms.iter().filter(|term| count(line, term) > 0).count())
        .enumerate()
        .max_by_key(|&(index, found)| (found, Reverse(index)))
        .unwrap_or((0, 0));
    let excerpt = match note.body.lines().nth(index) {
        Some(line) if found > 0 => excerpt(&with_text_below(&note.body, index, line), terms),
        _ => String::new(),
    };
    Some(Hit {
        vault: vault.name.clone(),
        line: if found > 0 { note.body_line + index } else { 1 },
        excerpt,
        rank: (matched, note.in_force(), score),
        note,
    })
}

/// Adds the text that follows a heading, which says little on its own.
fn with_text_below(body: &str, index: usize, line: &str) -> String {
    let below = body.lines().skip(index + 1).find(|l| !l.trim().is_empty());
    match below {
        Some(text) if is_heading(line) && !is_heading(text) => {
            format!("{} — {}", line.trim(), text.trim())
        }
        _ => line.to_string(),
    }
}

fn is_heading(line: &str) -> bool {
    let line = line.trim_start();
    line.starts_with('#') && line.trim_start_matches('#').starts_with(' ')
}

/// Splits into words, without case or accents.
fn words(text: &str) -> Vec<String> {
    let folded: String = text
        .nfd()
        .filter(|&c| !is_combining_mark(c))
        .flat_map(char::to_lowercase)
        .collect();
    folded
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect()
}

/// Counts the words that start with `term`: "port" finds "ports", not "important".
fn count(words: &[String], term: &str) -> usize {
    words.iter().filter(|word| word.starts_with(term)).count()
}

/// Cuts a long line around the first word that matches.
fn excerpt(line: &str, terms: &[String]) -> String {
    let line = line.trim();
    if line.chars().count() <= EXCERPT_LENGTH {
        return line.to_string();
    }
    let parts: Vec<&str> = line.split_whitespace().collect();
    let first = parts
        .iter()
        .position(|part| {
            let found = words(part);
            terms.iter().any(|term| count(&found, term) > 0)
        })
        .unwrap_or(0);
    let start = first.saturating_sub(8);
    let rest = parts[start..].join(" ");
    let mut cut: String = rest.chars().take(EXCERPT_LENGTH).collect();
    if cut.len() < rest.len() {
        cut.push('…');
    }
    if start > 0 {
        cut.insert(0, '…');
    }
    cut
}

impl fmt::Display for Hit {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "[{}] {}:{}",
            self.vault,
            self.note.path.display(),
            self.line
        )?;
        let shown: Vec<String> = SHOWN
            .iter()
            .filter_map(|key| Some(format!("{key}: {}", self.note.property(key)?)))
            .collect();
        if !shown.is_empty() {
            write!(f, "\n    {}", shown.join(" · "))?;
        }
        if !self.excerpt.is_empty() {
            write!(f, "\n    > {}", self.excerpt)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::vault::list_vaults;

    fn find(query: &str) -> Vec<String> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/home/knowledge");
        let results = search(&list_vaults(&root).unwrap(), query, &Filter::default(), 10).unwrap();
        results.hits.iter().map(|hit| hit.note.name()).collect()
    }

    #[test]
    fn ignores_case_and_accents() {
        for query in ["sociétés", "SOCIETES", "socie\u{301}te\u{301}s"] {
            assert_eq!(
                find(query),
                ["Un seul coffre pour toutes les sociétés"],
                "{query}"
            );
        }
    }

    #[test]
    fn filters_by_project_and_status() {
        let note = Note::parse(
            "a.md".into(),
            "---\nproject: [Website, billing]\nstatus: draft\n---\n",
        );
        for (project, status, expected) in [
            (None, None, true),
            (Some("website"), None, true),
            (Some("billing"), Some("DRAFT"), true),
            (Some("bill"), None, false),
            (Some("billing"), Some("raw"), false),
        ] {
            let filter = Filter {
                project: project.map(str::to_string),
                status: status.map(str::to_string),
            };
            assert_eq!(filter.keeps(&note), expected, "{filter:?}");
        }
    }

    #[test]
    fn matches_the_start_of_words_only() {
        assert_eq!(count(&words("ports, important"), "port"), 1);
    }

    #[test]
    fn puts_archived_notes_after_those_in_force() {
        assert_eq!(
            find("port"),
            ["Local port already in use", "Old port notes"]
        );
    }

    #[test]
    fn puts_notes_with_more_query_words_first() {
        assert_eq!(find("billing port windows")[0], "Local port already in use");
    }

    #[test]
    fn refuses_a_query_without_words() {
        assert!(matches!(
            search(&[], " ?! ", &Filter::default(), 10),
            Err(Error::EmptyQuery)
        ));
    }

    #[test]
    fn shows_the_text_under_a_matching_heading() {
        let vault = Vault {
            name: "Memory".into(),
            path: PathBuf::new(),
        };
        for (body, expected) in [
            (
                "Intro\n## Decision\n\nUse Rust.\nMore.",
                "## Decision — Use Rust.",
            ),
            ("## Decision\n\n## Links\nText", "## Decision"),
            ("## Decision", "## Decision"),
            ("#decision\nText", "#decision"),
            ("The decision\nText", "The decision"),
        ] {
            let note = Note::parse("a.md".into(), body);
            let hit = match_note(&vault, note, &["decision".into()]).unwrap();
            assert_eq!(hit.excerpt, expected);
            assert!(body.lines().nth(hit.line - 1).unwrap().contains("ecision"));
        }
    }

    #[test]
    fn cuts_long_lines_around_the_match() {
        let line = format!("{}needle {}", "before ".repeat(60), "after ".repeat(60));
        let cut = excerpt(&line, &["needle".into()]);
        assert!(cut.starts_with('…') && cut.ends_with('…') && cut.contains("needle"));
        assert!(cut.chars().count() <= EXCERPT_LENGTH + 2);
    }
}
