// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::{collections::BTreeMap, path::PathBuf};

#[derive(Debug)]
pub struct Note {
    /// Relative to the vault.
    pub path: PathBuf,
    /// Top-level properties. A list becomes one string: `a, b`.
    pub properties: BTreeMap<String, String>,
    pub body: String,
    /// Line of the file where the body starts, counted from 1.
    pub body_line: usize,
}

impl Note {
    pub fn parse(path: PathBuf, text: &str) -> Note {
        let text = text.trim_start_matches('\u{feff}');
        let lines: Vec<&str> = text.lines().collect();
        let end = match lines.first() {
            Some(first) if first.trim_end() == "---" => lines
                .iter()
                .skip(1)
                .position(|line| line.trim_end() == "---"),
            _ => None,
        };
        let (properties, start) = match end {
            Some(count) => (parse_properties(&lines[1..=count]), count + 2),
            None => (BTreeMap::new(), 0),
        };
        Note {
            path,
            properties,
            body: lines[start..].join("\n"),
            body_line: start + 1,
        }
    }

    pub fn name(&self) -> String {
        let stem = self.path.file_stem().unwrap_or_default();
        stem.to_string_lossy().into_owned()
    }

    /// The value of a property, or `None` if it is missing or empty.
    pub fn property(&self, key: &str) -> Option<&str> {
        self.properties
            .get(key)
            .map(String::as_str)
            .filter(|value| !value.is_empty())
    }

    /// Whether a property is this value, or a list that contains it, ignoring case.
    pub fn has(&self, key: &str, value: &str) -> bool {
        self.property(key).is_some_and(|items| {
            items
                .split(", ")
                .any(|item| item.to_lowercase() == value.to_lowercase())
        })
    }

    /// False for what no longer applies, or was never approved.
    pub fn in_force(&self) -> bool {
        !self.path.starts_with("90-99 - Archives")
            && !matches!(
                self.property("status"),
                Some("superseded" | "deprecated" | "archived" | "draft")
            )
    }
}

// shortcut: only top-level `key: value` and simple lists, use a YAML crate if nested properties matter.
fn parse_properties(lines: &[&str]) -> BTreeMap<String, String> {
    let mut properties: BTreeMap<String, String> = BTreeMap::new();
    let mut current = String::new();
    for line in lines {
        if let Some(item) = line.trim_start().strip_prefix("- ") {
            if let Some(value) = properties.get_mut(&current) {
                if !value.is_empty() {
                    value.push_str(", ");
                }
                value.push_str(unquote(item));
            }
        } else if !line.starts_with([' ', '\t'])
            && let Some((key, value)) = line.split_once(':')
        {
            current = key.trim().to_string();
            properties.insert(current.clone(), parse_value(value.trim()));
        }
    }
    properties
}

fn parse_value(value: &str) -> String {
    let list = value
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'));
    match list {
        // `[[Note]]` is a link, not a list.
        Some(items) if !items.starts_with('[') => {
            items.split(',').map(unquote).collect::<Vec<_>>().join(", ")
        }
        _ => unquote(value).to_string(),
    }
}

fn unquote(value: &str) -> &str {
    value.trim().trim_matches(['"', '\''])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_properties_and_body() {
        let text = "---\naliases:\n  - \"First\"\n  - Second\ntools: [docker, 'git']\nrepo: https://example.com\nlink: [[Note]]\nend:\n---\nBody\n";
        let note = Note::parse("a/My note.md".into(), text);
        assert_eq!(note.name(), "My note");
        assert_eq!(note.property("aliases"), Some("First, Second"));
        assert_eq!(note.property("tools"), Some("docker, git"));
        assert_eq!(note.property("repo"), Some("https://example.com"));
        assert_eq!(note.property("link"), Some("[[Note]]"));
        assert_eq!(note.property("end"), None);
        assert_eq!((note.body.as_str(), note.body_line), ("Body", 10));
    }

    #[test]
    fn accepts_windows_line_endings_and_a_byte_order_mark() {
        let note = Note::parse(
            "a.md".into(),
            "\u{feff}---\r\nstatus: draft\r\n---\r\nBody\r\n",
        );
        assert_eq!(note.property("status"), Some("draft"));
        assert_eq!(note.body, "Body");
        assert!(!note.in_force());
    }

    #[test]
    fn keeps_everything_without_closed_properties() {
        for text in ["", "Just text", "---\nstatus: draft"] {
            let note = Note::parse("a.md".into(), text);
            assert_eq!(note.body, text);
            assert!(note.properties.is_empty());
        }
    }
}
