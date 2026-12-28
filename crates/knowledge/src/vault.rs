// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::{
    fs,
    path::{Component, Path, PathBuf},
};

use crate::error::{Error, Result};

/// The vault shared by every company.
pub const GLOBAL_VAULT: &str = "Memory";
const EMPTY_MODEL: &str = "Template";
const NOTE_TEMPLATES: &str = "00-09 - System/02 - Templates";

#[derive(Debug, Clone)]
pub struct Vault {
    pub name: String,
    pub path: PathBuf,
}

/// Finds the folder that holds the vaults, directly under `home`.
pub fn find_root(home: &Path) -> Option<PathBuf> {
    for name in ["knowledge", "Knowledge"] {
        let candidate = home.join(name);
        if candidate.is_dir() {
            return Some(candidate);
        }
    }
    None
}

pub fn is_vault(path: &Path) -> bool {
    path.join("80-89 - AI").is_dir()
}

/// Lists the vaults directly under `root`, sorted by name.
pub fn list_vaults(root: &Path) -> Result<Vec<Vault>> {
    let io_error = |error| Error::Io(root.to_path_buf(), error);
    let mut vaults = Vec::new();
    for entry in fs::read_dir(root).map_err(io_error)? {
        let entry = entry.map_err(io_error)?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name != EMPTY_MODEL && !name.starts_with('.') && is_vault(&entry.path()) {
            vaults.push(Vault {
                name,
                path: entry.path(),
            });
        }
    }
    if vaults.is_empty() {
        return Err(Error::NoVaults(root.to_path_buf()));
    }
    vaults.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(vaults)
}

/// Keeps the vaults called `names`, ignoring case. No name keeps them all.
pub fn select(vaults: Vec<Vault>, names: &[String]) -> Result<Vec<Vault>> {
    let same = |vault: &Vault, name: &String| vault.name.to_lowercase() == name.to_lowercase();
    if let Some(unknown) = names
        .iter()
        .find(|name| !vaults.iter().any(|vault| same(vault, name)))
    {
        return Err(Error::UnknownVault {
            name: unknown.clone(),
            available: vaults.into_iter().map(|vault| vault.name).collect(),
        });
    }
    Ok(vaults
        .into_iter()
        .filter(|vault| names.is_empty() || names.iter().any(|name| same(vault, name)))
        .collect())
}

impl Vault {
    /// Lists the notes to search, as paths relative to the vault. The second
    /// list holds the folders that could not be read.
    pub fn notes(&self) -> (Vec<PathBuf>, Vec<PathBuf>) {
        let (mut notes, mut unreadable) = (Vec::new(), Vec::new());
        let mut folders = vec![PathBuf::new()];
        while let Some(folder) = folders.pop() {
            let Ok(entries) = fs::read_dir(self.path.join(&folder)) else {
                unreadable.push(folder);
                continue;
            };
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                let relative = folder.join(entry.file_name());
                // `file_type` does not follow links, so a link never leads out of the vault.
                let Ok(kind) = entry.file_type() else {
                    unreadable.push(relative);
                    continue;
                };
                if name.starts_with('.') {
                    continue;
                }
                if kind.is_dir() && relative != Path::new(NOTE_TEMPLATES) {
                    folders.push(relative);
                } else if kind.is_file() && is_searchable(&name) {
                    notes.push(relative);
                }
            }
        }
        notes.sort();
        (notes, unreadable)
    }

    /// Reads one note. `path` comes from an agent: it must stay in the vault.
    pub fn read_note(&self, path: &str) -> Result<String> {
        let not_found = || Error::NoteNotFound(path.to_string());
        let vault = self.path.canonicalize().map_err(|_| not_found())?;
        let file = vault.join(path).canonicalize().map_err(|_| not_found())?;
        let relative = file.strip_prefix(&vault).map_err(|_| not_found())?;
        let hidden = relative.components().any(|part| {
            matches!(part, Component::Normal(name) if name.to_string_lossy().starts_with('.'))
        });
        if hidden || file.extension().is_none_or(|extension| extension != "md") {
            return Err(not_found());
        }
        read_lossy(&file)
    }
}

/// Reads a file, replacing invalid UTF-8 instead of ignoring the whole note.
pub fn read_lossy(path: &Path) -> Result<String> {
    fs::read(path)
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .map_err(|error| Error::Io(path.to_path_buf(), error))
}

fn is_searchable(name: &str) -> bool {
    name.ends_with(".md")
        && !name.contains(".sync-conflict-")
        // A drawing is mostly compressed data.
        && !name.ends_with(".excalidraw.md")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixtures() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
    }

    fn vaults() -> Vec<Vault> {
        list_vaults(&fixtures().join("home/knowledge")).unwrap()
    }

    fn names(vaults: &[Vault]) -> Vec<&str> {
        vaults.iter().map(|vault| vault.name.as_str()).collect()
    }

    #[test]
    fn finds_the_root_under_home() {
        let home = fixtures().join("home");
        assert_eq!(find_root(&home), Some(home.join("knowledge")));
    }

    #[test]
    fn returns_none_without_a_root() {
        assert_eq!(find_root(&fixtures()), None);
    }

    #[test]
    fn lists_vaults_without_the_empty_model() {
        assert_eq!(names(&vaults()), ["Company A", "Company B", "Memory"]);
    }

    #[test]
    fn selects_vaults_ignoring_case() {
        let selected = select(vaults(), &["memory".into()]).unwrap();
        assert_eq!(names(&selected), ["Memory"]);
        assert_eq!(select(vaults(), &[]).unwrap().len(), 3);
        assert!(select(vaults(), &["Nobody".into()]).is_err());
    }

    #[test]
    fn skips_templates_conflicts_and_hidden_files() {
        let memory = select(vaults(), &["Memory".into()]).unwrap().remove(0);
        let (notes, unreadable) = memory.notes();
        let notes: Vec<_> = notes
            .iter()
            .map(|note| note.file_name().unwrap().to_str().unwrap())
            .collect();
        assert_eq!(
            notes,
            [
                "DEC-0001 One vault per company.md",
                "Local port already in use.md",
                "Un seul coffre pour toutes les sociétés.md",
                "Old port notes.md",
            ]
        );
        assert!(unreadable.is_empty());
    }

    #[test]
    fn reads_only_notes_of_the_vault() {
        let memory = select(vaults(), &["Memory".into()]).unwrap().remove(0);
        assert!(
            memory
                .read_note("80-89 - AI/85 - Solutions/Local port already in use.md")
                .unwrap()
                .contains("Get-NetTCPConnection")
        );
        let outside = fixtures().join("home/knowledge/Company A/AGENTS.md");
        for path in [
            "../Company A/AGENTS.md",
            outside.to_str().unwrap(),
            ".obsidian/hidden.md",
            ".obsidian/app.json",
            "80-89 - AI",
            "nothing.md",
        ] {
            assert!(
                matches!(memory.read_note(path), Err(Error::NoteNotFound(_))),
                "{path}"
            );
        }
    }
}
