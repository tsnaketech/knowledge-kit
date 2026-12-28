// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::{fmt, fs, io, path::Path};

use crate::{
    error::{Error, Result},
    vault::Vault,
};

const HANDOFFS: &str = "80-89 - AI/83 - Handoffs";

#[derive(Debug)]
pub struct Handoff {
    pub vault: String,
    /// Relative to the vault.
    pub path: String,
    pub text: String,
    /// Copies left by Syncthing when two machines wrote at the same time.
    pub conflicts: Vec<String>,
}

/// Finds the handoff of a project. Several handoffs are an error: only the
/// user knows which one is right.
pub fn find(vaults: &[Vault], project: &str) -> Result<Option<Handoff>> {
    if project.trim().is_empty() {
        return Err(Error::EmptyProject);
    }
    let mut found = Vec::new();
    for vault in vaults {
        for folder in folders(vault, project)? {
            let path = format!("{HANDOFFS}/{folder}/Handoff.md");
            let conflicts = names(&vault.path.join(HANDOFFS).join(&folder), false)?
                .into_iter()
                .filter(|name| name.starts_with("Handoff.sync-conflict-"))
                .collect();
            match vault.read_note(&path) {
                Ok(text) => found.push(Handoff {
                    vault: vault.name.clone(),
                    path,
                    text,
                    conflicts,
                }),
                Err(Error::NoteNotFound(_)) => {}
                Err(error) => return Err(error),
            }
        }
    }
    if found.len() > 1 {
        return Err(Error::SeveralHandoffs(
            found.iter().map(Handoff::place).collect(),
        ));
    }
    Ok(found.pop())
}

/// The folders of a project: `83.NN - KEY`.
fn folders(vault: &Vault, project: &str) -> Result<Vec<String>> {
    let mut folders = names(&vault.path.join(HANDOFFS), true)?;
    folders.retain(|name| {
        name.strip_prefix("83.")
            .and_then(|rest| rest.split_once(" - "))
            .is_some_and(|(number, key)| {
                !number.is_empty()
                    && number.chars().all(|c| c.is_ascii_digit())
                    && key.to_lowercase() == project.to_lowercase()
            })
    });
    Ok(folders)
}

/// Lists the folders, or everything else, directly under `path`. Links are not
/// followed, and a missing `path` is empty.
fn names(path: &Path, want_folders: bool) -> Result<Vec<String>> {
    let failed = |error| Error::Io(path.to_path_buf(), error);
    let entries = match fs::read_dir(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        entries => entries.map_err(failed)?,
    };
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.map_err(failed)?;
        if entry.file_type().map_err(failed)?.is_dir() == want_folders {
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    names.sort();
    Ok(names)
}

impl Handoff {
    fn place(&self) -> String {
        format!("[{}] {}", self.vault, self.path)
    }

    /// What to tell the reader when there are conflict copies.
    pub fn warning(&self) -> Option<String> {
        (!self.conflicts.is_empty()).then(|| {
            format!(
                "two machines changed this handoff at the same time, compare it with: {}",
                self.conflicts.join(", ")
            )
        })
    }
}

impl fmt::Display for Handoff {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}\n\n{}", self.place(), self.text)
    }
}
