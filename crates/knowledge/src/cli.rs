// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::{
    io::{self, Write},
    path::PathBuf,
    process::ExitCode,
};

use clap::{Args, Parser, Subcommand, builder::NonEmptyStringValueParser};

use crate::{
    config::vault_root,
    error::{Error, Result},
    handoff, mcp,
    search::{Filter, search},
    vault::{list_vaults, select},
};

/// Search Obsidian vaults organized with Johnny.Decimal.
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Search the notes. Exits with 1 when nothing is found
    Search {
        /// Words to look for, ignoring case and accents
        #[arg(required = true)]
        query: Vec<String>,
        /// Only the notes of this project
        #[arg(long, value_name = "KEY", value_parser = NonEmptyStringValueParser::new())]
        project: Option<String>,
        /// Only the notes with this status, such as validated
        #[arg(long, value_parser = NonEmptyStringValueParser::new())]
        status: Option<String>,
        /// Maximum number of results
        #[arg(short = 'n', long, default_value_t = 10)]
        limit: usize,
        #[command(flatten)]
        scope: Scope,
    },
    /// Show the handoff of a project. Exits with 1 when nothing is found
    Handoff {
        /// Project key, ignoring case
        #[arg(value_name = "KEY")]
        project: String,
        #[command(flatten)]
        scope: Scope,
    },
    /// Print a whole note. Exits with 1 when it does not exist
    Read {
        /// Vault name, as shown between brackets by search
        vault: String,
        /// Path of the note in the vault, as shown by search, without the line number
        path: String,
        #[command(flatten)]
        root: Root,
    },
    /// List the vaults, one name per line
    Vaults {
        #[command(flatten)]
        root: Root,
    },
    /// Serve the notes to an AI agent over MCP, on standard input and output
    Mcp {
        #[command(flatten)]
        scope: Scope,
    },
}

#[derive(Args)]
struct Root {
    /// Folder that holds the vaults [default: the one in ~/.claude/CLAUDE.md, then ~/knowledge]
    #[arg(long)]
    root: Option<PathBuf>,
}

#[derive(Args)]
struct Scope {
    #[command(flatten)]
    root: Root,
    /// Use only this vault; repeat it for several [default: all]
    #[arg(long = "vault", value_name = "NAME")]
    vaults: Vec<String>,
}

pub fn run() -> ExitCode {
    let result = match Cli::parse().command {
        Command::Search {
            query,
            project,
            status,
            limit,
            scope,
        } => run_search(&query.join(" "), &Filter { project, status }, limit, scope),
        Command::Handoff { project, scope } => run_handoff(&project, scope),
        Command::Read { vault, path, root } => run_read(vault, &path, root),
        Command::Vaults { root } => run_vaults(root),
        Command::Mcp { scope } => run_mcp(scope),
    };
    result.unwrap_or_else(|error| {
        eprintln!("knowledge: {error}");
        ExitCode::from(2)
    })
}

impl Root {
    fn find(self) -> Result<PathBuf> {
        let home = std::env::home_dir().ok_or(Error::RootNotFound)?;
        vault_root(self.root, &home)
    }
}

fn run_search(query: &str, filter: &Filter, limit: usize, scope: Scope) -> Result<ExitCode> {
    let vaults = select(list_vaults(&scope.root.find()?)?, &scope.vaults)?;
    let results = search(&vaults, query, filter, limit)?;
    for path in &results.unreadable {
        eprintln!("knowledge: could not read {}", path.display());
    }
    let mut out = io::stdout().lock();
    for hit in &results.hits {
        // The reader may close early, as `head` does.
        if writeln!(out, "{hit}").is_err() {
            return Ok(ExitCode::SUCCESS);
        }
    }
    if results.total > results.hits.len() {
        eprintln!(
            "{} of {} results, use --limit to see more",
            results.hits.len(),
            results.total
        );
    }
    Ok(if results.total == 0 {
        eprintln!("No result.");
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}

fn run_handoff(project: &str, scope: Scope) -> Result<ExitCode> {
    let vaults = select(list_vaults(&scope.root.find()?)?, &scope.vaults)?;
    let Some(handoff) = handoff::find(&vaults, project)? else {
        eprintln!("No handoff for \"{project}\".");
        return Ok(ExitCode::FAILURE);
    };
    if let Some(warning) = handoff.warning() {
        eprintln!("knowledge: {warning}");
    }
    // The reader may close early, as `head` does.
    let _ = write!(io::stdout().lock(), "{handoff}");
    Ok(ExitCode::SUCCESS)
}

fn run_read(vault: String, path: &str, root: Root) -> Result<ExitCode> {
    let vaults = select(list_vaults(&root.find()?)?, &[vault])?;
    match vaults[0].read_note(path) {
        Ok(text) => {
            // The reader may close early, as `head` does.
            let _ = write!(io::stdout().lock(), "{text}");
            Ok(ExitCode::SUCCESS)
        }
        Err(error @ Error::NoteNotFound(_)) => {
            eprintln!("knowledge: {error}");
            Ok(ExitCode::FAILURE)
        }
        Err(error) => Err(error),
    }
}

fn run_vaults(root: Root) -> Result<ExitCode> {
    let mut out = io::stdout().lock();
    for vault in list_vaults(&root.find()?)? {
        // The reader may close early, as `head` does.
        if writeln!(out, "{}", vault.name).is_err() {
            break;
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn run_mcp(scope: Scope) -> Result<ExitCode> {
    mcp::serve(scope.root.find()?, scope.vaults)?;
    Ok(ExitCode::SUCCESS)
}
