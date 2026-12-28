// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::{fmt, io, path::PathBuf};

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug)]
pub enum Error {
    /// No configured root, and no `knowledge` folder in the home folder.
    RootNotFound,
    /// The configured root does not exist. Never replaced by another folder.
    RootMissing(PathBuf),
    NoVaults(PathBuf),
    UnknownVault {
        name: String,
        available: Vec<String>,
    },
    EmptyQuery,
    EmptyProject,
    /// Where each one is.
    SeveralHandoffs(Vec<String>),
    NoteNotFound(String),
    Io(PathBuf, io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::RootNotFound => write!(
                f,
                "vault root not found: use --root, or add \"Vault root on this machine: /path\" to ~/.claude/CLAUDE.md"
            ),
            Error::RootMissing(path) => {
                write!(f, "the vault root does not exist: {}", path.display())
            }
            Error::NoVaults(root) => write!(f, "no vault in {}", root.display()),
            Error::UnknownVault { name, available } => write!(
                f,
                "unknown vault \"{name}\"; available: {}",
                available.join(", ")
            ),
            Error::EmptyQuery => write!(f, "the query contains no word to search for"),
            Error::EmptyProject => write!(f, "the project key is empty"),
            Error::SeveralHandoffs(places) => write!(
                f,
                "several handoffs for this project:\n  {}",
                places.join("\n  ")
            ),
            Error::NoteNotFound(path) => write!(f, "no such note in this vault: {path}"),
            Error::Io(path, error) => write!(f, "{}: {error}", path.display()),
        }
    }
}

impl std::error::Error for Error {}
