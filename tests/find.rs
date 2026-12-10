// SPDX-FileCopyrightText: 2026 Vitaliy Zarubin <keygenqt@yandex.ru>
// SPDX-License-Identifier: Apache-2.0

//! Cascade integration: fallback walk on a fresh sandbox, early exit,
//! hidden and gitignored entries.

mod common;

use common::Sandbox;
use spotpath::{Finder, find_first};

#[test]
fn find_first_fast_path() {
    let sandbox = Sandbox::new();
    let file = sandbox.touch("report.txt");
    let first = find_first(file.to_str().unwrap()).unwrap();
    assert_eq!(first, Some(file));
}

#[test]
fn finds_fresh_file_via_fallback_walk() {
    let sandbox = Sandbox::new();
    let file = sandbox.touch("src/pages/chat/MarkdownView.jsx");
    // A fresh temp file cannot be in any index database yet — the
    // walk stage must produce it.
    let paths = Finder::new()
        .root(sandbox.path())
        .find("src/pages/chat/MarkdownView.jsx")
        .unwrap();
    assert_eq!(paths, vec![file]);
}

#[test]
fn fallback_disabled_leaves_fresh_file_unfound() {
    let sandbox = Sandbox::new();
    sandbox.touch("src/pages/chat/MarkdownView.jsx");
    // Assumes system indexers do not index the OS temp dir — true
    // by default on macOS and Linux.
    let paths = Finder::new()
        .root(sandbox.path())
        .fallback_walk(false)
        .find("src/pages/chat/MarkdownView.jsx")
        .unwrap();
    assert!(paths.is_empty());
}

#[test]
fn max_results_caps_the_output() {
    let sandbox = Sandbox::new();
    let first = sandbox.touch("a/shared/one.txt");
    let second = sandbox.touch("b/shared/one.txt");
    let all = Finder::new()
        .root(sandbox.path())
        .find("shared/one.txt")
        .unwrap();
    assert_eq!(all.len(), 2);
    let capped = Finder::new()
        .root(sandbox.path())
        .max_results(1)
        .find("shared/one.txt")
        .unwrap();
    assert_eq!(capped.len(), 1);
    assert!(capped[0] == first || capped[0] == second);
}

#[test]
fn hidden_entries_skipped_by_default() {
    let sandbox = Sandbox::new();
    sandbox.touch(".secret/hidden.txt");
    let paths = Finder::new()
        .root(sandbox.path())
        .find("hidden.txt")
        .unwrap();
    assert!(paths.is_empty());
}

#[test]
fn hidden_entries_found_when_allowed() {
    let sandbox = Sandbox::new();
    let file = sandbox.touch(".secret/hidden.txt");
    let paths = Finder::new()
        .root(sandbox.path())
        .ignore_hidden(false)
        .find("hidden.txt")
        .unwrap();
    assert_eq!(paths, vec![file]);
}

#[test]
fn gitignored_entries_skipped() {
    let sandbox = Sandbox::new();
    sandbox.mkdir(".git");
    std::fs::write(sandbox.path().join(".gitignore"), b"skipme.txt\n").unwrap();
    sandbox.touch("skipme.txt");
    let paths = Finder::new()
        .root(sandbox.path())
        .find("skipme.txt")
        .unwrap();
    assert!(paths.is_empty());
}
