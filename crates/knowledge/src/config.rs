// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::{
    error::{Error, Result},
    vault::find_root,
};

/// Same files and same wording as the `memory-*` skills.
const INSTRUCTION_FILES: [&str; 2] = [".claude/CLAUDE.md", ".codex/AGENTS.md"];
const MARKERS: [&str; 2] = [
    "Vault root on this machine",
    "Racine des coffres sur cette machine",
];

/// Finds the vault root: the explicit one, then the one written in the global
/// instructions, then `knowledge` in the home folder.
pub fn vault_root(explicit: Option<PathBuf>, home: &Path) -> Result<PathBuf> {
    let configured = explicit.or_else(|| {
        INSTRUCTION_FILES
            .iter()
            .filter_map(|file| fs::read_to_string(home.join(file)).ok())
            .find_map(|text| root_from_instructions(&text, home))
    });
    match configured {
        Some(root) if root.is_dir() => Ok(root),
        Some(root) => Err(Error::RootMissing(root)),
        None => find_root(home).ok_or(Error::RootNotFound),
    }
}

fn root_from_instructions(text: &str, home: &Path) -> Option<PathBuf> {
    text.lines().find_map(|line| {
        let after = MARKERS
            .iter()
            .find_map(|marker| line.split_once(marker))
            .map(|(_, after)| after)?;
        // Only the first colon separates: a Windows path contains another one.
        let (_, path) = after.split_once(':')?;
        let path = path.trim().trim_matches(['`', '"', '*']).trim();
        if path.is_empty() {
            return None;
        }
        Some(match path.strip_prefix("~/") {
            Some(rest) => home.join(rest),
            None => PathBuf::from(path),
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root(text: &str) -> Option<PathBuf> {
        root_from_instructions(text, Path::new("/home/me"))
    }

    #[test]
    fn reads_the_root_in_both_languages() {
        let expected = Some(PathBuf::from("/srv/my notes"));
        assert_eq!(
            root("# Me\nVault root on this machine: /srv/my notes\n"),
            expected
        );
        assert_eq!(
            root("Racine des coffres sur cette machine : `/srv/my notes`"),
            expected
        );
    }

    #[test]
    fn handles_home_and_windows_paths() {
        assert_eq!(
            root("Vault root on this machine: ~/notes"),
            Some(PathBuf::from("/home/me/notes"))
        );
        assert_eq!(
            root(r"Vault root on this machine: C:\notes"),
            Some(PathBuf::from(r"C:\notes"))
        );
        assert_eq!(root("Vault root on this machine:"), None);
    }

    #[test]
    fn a_missing_explicit_root_is_an_error() {
        let home = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/home");
        let result = vault_root(Some(home.join("nowhere")), &home);
        assert!(matches!(result, Err(Error::RootMissing(_))));
    }
}
