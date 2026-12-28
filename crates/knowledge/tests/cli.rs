// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Runs the real program, on the fake vaults in `fixtures/home` only.

use std::{
    io::Write,
    path::PathBuf,
    process::{Command, Output, Stdio},
};

use rmcp::serde_json::{Value, json};

fn knowledge(args: &[&str]) -> Command {
    let home = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/home");
    let mut command = Command::new(env!("CARGO_BIN_EXE_knowledge"));
    command
        .args(args)
        .env("HOME", &home)
        .env("USERPROFILE", &home);
    command
}

fn run(args: &[&str]) -> (i32, String, String) {
    let Output {
        status,
        stdout,
        stderr,
    } = knowledge(args).output().unwrap();
    let text = |bytes| String::from_utf8(bytes).unwrap();
    (status.code().unwrap(), text(stdout), text(stderr))
}

/// Calls tools on a new server and returns the initialize result, then each tool result.
fn mcp(args: &[&str], calls: &[(&str, Value)]) -> Vec<Value> {
    let mut child = knowledge(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut messages = vec![
        json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {
            "protocolVersion": "2025-06-18", "capabilities": {},
            "clientInfo": {"name": "test", "version": "0"}}}),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
    ];
    for (index, (name, arguments)) in calls.iter().enumerate() {
        messages.push(
            json!({"jsonrpc": "2.0", "id": index + 1, "method": "tools/call",
            "params": {"name": name, "arguments": arguments}}),
        );
    }
    let mut stdin = child.stdin.take().unwrap();
    for message in messages {
        writeln!(stdin, "{message}").unwrap();
    }
    drop(stdin);
    let output = child.wait_with_output().unwrap();
    // Every line must be JSON: a stray print would break the protocol.
    let mut replies: Vec<Value> = String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|line| rmcp::serde_json::from_str(line).unwrap())
        .collect();
    replies.sort_by_key(|reply| reply["id"].as_u64());
    assert_eq!(replies.len(), calls.len() + 1, "{replies:?}");
    replies
        .into_iter()
        .map(|reply| reply["result"].clone())
        .collect()
}

fn text(result: &Value) -> &str {
    result["content"][0]["text"].as_str().unwrap()
}

#[test]
fn search_prints_source_status_and_excerpt() {
    let (code, stdout, _) = run(&["search", "port", "windows"]);
    assert_eq!(code, 0);
    let path = PathBuf::from("80-89 - AI")
        .join("85 - Solutions")
        .join("Local port already in use.md");
    assert!(
        stdout.starts_with(&format!(
            "[Memory] {}:9\n    type: solution · status: validated · date: 2026-01-12\n    > A service cannot open its port on Windows.\n",
            path.display()
        )),
        "{stdout}"
    );
}

#[test]
fn search_covers_all_vaults_unless_told_otherwise() {
    let (_, stdout, _) = run(&["search", "invoice"]);
    assert!(stdout.contains("[Company A]") && stdout.contains("[Company B]"));
    let (_, stdout, _) = run(&["search", "invoice", "--vault", "company a"]);
    assert!(stdout.contains("[Company A]") && !stdout.contains("[Company B]"));
}

#[test]
fn search_reports_limits_misses_and_errors() {
    let (code, stdout, stderr) = run(&["search", "port", "-n", "1"]);
    assert_eq!((code, stdout.matches("[Memory]").count()), (0, 1));
    assert!(stderr.contains("1 of 2 results"));
    assert_eq!(run(&["search", "zebra"]).0, 1);
    let (code, _, stderr) = run(&["search", "port", "--vault", "Nobody"]);
    assert_eq!(code, 2);
    assert!(stderr.contains("available: Company A, Company B, Memory"));
    assert_eq!(run(&["search", "port", "--root", "/nowhere"]).0, 2);
}

#[test]
fn mcp_searches_a_company_only_when_named() {
    let replies = mcp(
        &["mcp"],
        &[
            ("search", json!({"query": "invoice"})),
            ("search", json!({"query": "invoice", "vault": "Company A"})),
        ],
    );
    let instructions = replies[0]["instructions"].as_str().unwrap();
    assert!(instructions.contains("Vaults: Company A, Company B, Memory."));
    assert_eq!(
        text(&replies[1]),
        "0 of 0 results. Searched: Memory. Not searched: Company A, Company B."
    );
    assert!(text(&replies[2]).contains("project: billing"));
    assert!(!text(&replies[2]).contains("[Company B]"));
}

#[test]
fn mcp_reads_notes_but_nothing_outside_the_vault() {
    let read = |vault: &str, path: &str| ("read_note", json!({"vault": vault, "path": path}));
    let replies = mcp(
        &["mcp"],
        &[
            read(
                "Company A",
                "80-89 - AI/83 - Handoffs/83.01 - billing/Handoff.md",
            ),
            read("Memory", "../Company A/AGENTS.md"),
        ],
    );
    assert!(text(&replies[1]).contains("Send the first invoice."));
    assert_eq!(replies[2]["isError"], json!(true));
}

#[test]
fn mcp_can_be_limited_to_some_vaults() {
    let replies = mcp(
        &["mcp", "--vault", "Company A"],
        &[
            ("search", json!({"query": "invoice", "vault": "Company B"})),
            ("search", json!({"query": "invoice", "vault": "Company A"})),
            (
                "read_note",
                json!({"vault": "Company B", "path": "AGENTS.md"}),
            ),
        ],
    );
    assert!(
        !replies[0]["instructions"]
            .as_str()
            .unwrap()
            .contains("Company B")
    );
    assert_eq!(replies[1]["isError"], json!(true));
    assert!(text(&replies[2]).contains("[Company A]"));
    assert_eq!(replies[3]["isError"], json!(true));
}

#[test]
fn read_prints_one_note() {
    let path = "80-89 - AI/83 - Handoffs/83.01 - billing/Handoff.md";
    let note = include_str!(
        "fixtures/home/knowledge/Company A/80-89 - AI/83 - Handoffs/83.01 - billing/Handoff.md"
    );
    assert_eq!(
        run(&["read", "company a", path]),
        (0, note.to_string(), String::new())
    );
    for (vault, path, expected) in [
        ("Memory", path, 1),
        ("Memory", "../Company A/AGENTS.md", 1),
        ("Memory", ".obsidian/hidden.md", 1),
        ("Nobody", path, 2),
    ] {
        let (code, stdout, stderr) = run(&["read", vault, path]);
        assert_eq!((code, stdout.as_str()), (expected, ""), "{vault} {path}");
        assert!(!stderr.is_empty());
    }
    assert_eq!(run(&["read", "Memory"]).0, 2);
}

#[test]
fn vaults_lists_the_names() {
    assert_eq!(
        run(&["vaults"]),
        (0, "Company A\nCompany B\nMemory\n".into(), String::new())
    );
    assert_eq!(run(&["vaults", "--root", "/nowhere"]).0, 2);
}

#[test]
fn handoff_shows_the_whole_note() {
    let note = include_str!(
        "fixtures/home/knowledge/Company A/80-89 - AI/83 - Handoffs/83.01 - billing/Handoff.md"
    );
    let shown =
        format!("[Company A] 80-89 - AI/83 - Handoffs/83.01 - billing/Handoff.md\n\n{note}");
    assert_eq!(
        run(&["handoff", "Billing"]),
        (0, shown.clone(), String::new())
    );
    let (code, stdout, stderr) = run(&["handoff", "bill"]);
    assert_eq!((code, stdout.as_str()), (1, ""));
    assert!(stderr.contains("No handoff"));

    let replies = mcp(
        &["mcp"],
        &[
            ("handoff", json!({"project": "billing"})),
            (
                "handoff",
                json!({"project": "billing", "vault": "Company A"}),
            ),
        ],
    );
    assert_eq!(
        text(&replies[1]),
        "No handoff for \"billing\". Searched: Memory. Not searched: Company A, Company B."
    );
    assert_eq!(text(&replies[2]), shown);
}

#[test]
fn handoff_does_not_guess_and_reports_conflicts() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("handoffs");
    let _ = std::fs::remove_dir_all(&root);
    let conflict = "Handoff.sync-conflict-20260112-101010-ABCDEFG.md";
    for (folder, name) in [
        ("83.01 - twice", "Handoff.md"),
        ("83.02 - twice", "Handoff.md"),
        ("83.03 - synced", "Handoff.md"),
        ("83.03 - synced", conflict),
    ] {
        let folder = root.join("Memory/80-89 - AI/83 - Handoffs").join(folder);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(name), "text").unwrap();
    }
    let root = root.to_str().unwrap();
    let (code, stdout, stderr) = run(&["handoff", "twice", "--root", root]);
    assert_eq!((code, stdout.as_str()), (2, ""));
    assert!(stderr.contains("83.01 - twice") && stderr.contains("83.02 - twice"));
    let (code, _, stderr) = run(&["handoff", "synced", "--root", root]);
    assert_eq!(code, 0);
    assert!(stderr.contains(conflict));
}

#[cfg(unix)]
#[test]
fn links_do_not_lead_out_of_a_vault() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("links");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("Memory/80-89 - AI")).unwrap();
    std::fs::write(root.join("private.md"), "zebra").unwrap();
    std::os::unix::fs::symlink(root.join("private.md"), root.join("Memory/link.md")).unwrap();
    let root = root.to_str().unwrap();
    assert_eq!(run(&["search", "zebra", "--root", root]).0, 1);
    let replies = mcp(
        &["mcp", "--root", root],
        &[("read_note", json!({"vault": "Memory", "path": "link.md"}))],
    );
    assert_eq!(replies[1]["isError"], json!(true));
}
