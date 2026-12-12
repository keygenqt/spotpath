// SPDX-FileCopyrightText: 2026 Vitaliy Zarubin <keygenqt@yandex.ru>
// SPDX-License-Identifier: Apache-2.0

//! Lookup contract: the absolute two-stat fast path, the file stage
//! and the parent directory stage of the relative input.

mod common;

use common::Sandbox;
use spotpath::{Finder, Lookup};

#[test]
fn existing_absolute_is_found() {
    let sandbox = Sandbox::new();
    let file = sandbox.touch("src/pages/MarkdownView.jsx");
    // The fast path ignores the search, so a missing root is irrelevant.
    let status = Finder::new()
        .root("/definitely/missing/root")
        .lookup(file.to_str().unwrap())
        .unwrap();
    assert_eq!(status, Lookup::Found(vec![file]));
}

#[test]
fn absent_absolute_with_existing_parent_is_vacant() {
    let sandbox = Sandbox::new();
    sandbox.mkdir("src/pages");
    let missing = sandbox.path().join("src/pages/NewFile.rs");
    let status = Finder::new()
        .root(sandbox.path())
        .lookup(missing.to_str().unwrap())
        .unwrap();
    assert_eq!(status, Lookup::Vacant(missing));
}

#[test]
fn absent_absolute_with_missing_parent_is_not_found() {
    let sandbox = Sandbox::new();
    let missing = sandbox.path().join("nope/NewFile.rs");
    let status = Finder::new()
        .root(sandbox.path())
        .lookup(missing.to_str().unwrap())
        .unwrap();
    assert_eq!(status, Lookup::NotFound);
}

#[test]
fn absent_absolute_with_file_parent_is_not_found() {
    let sandbox = Sandbox::new();
    sandbox.touch("existing.txt");
    let missing = sandbox.path().join("existing.txt/inner.txt");
    let status = Finder::new()
        .root(sandbox.path())
        .lookup(missing.to_str().unwrap())
        .unwrap();
    assert_eq!(status, Lookup::NotFound);
}

#[test]
fn single_relative_hit_is_found() {
    let sandbox = Sandbox::new();
    let file = sandbox.touch("src/pages/chat/MarkdownView.jsx");
    // A fresh temp file cannot be in any index database yet — the
    // walk stage must produce it.
    let status = Finder::new()
        .root(sandbox.path())
        .lookup("src/pages/chat/MarkdownView.jsx")
        .unwrap();
    assert_eq!(status, Lookup::Found(vec![file]));
}

#[test]
fn two_hits_stay_found_and_ambiguous() {
    let sandbox = Sandbox::new();
    sandbox.touch("a/shared/one.txt");
    sandbox.touch("b/shared/one.txt");
    let status = Finder::new()
        .root(sandbox.path())
        .lookup("shared/one.txt")
        .unwrap();
    assert!(matches!(status, Lookup::Found(ref hits) if hits.len() == 2));
}

#[test]
fn file_hits_are_capped_at_two() {
    let sandbox = Sandbox::new();
    sandbox.touch("a/one.txt");
    sandbox.touch("b/one.txt");
    sandbox.touch("c/one.txt");
    let status = Finder::new()
        .root(sandbox.path())
        .lookup("one.txt")
        .unwrap();
    assert!(matches!(status, Lookup::Found(ref hits) if hits.len() == 2));
}

#[test]
fn missing_file_in_existing_dir_is_vacant() {
    let sandbox = Sandbox::new();
    sandbox.touch("src/pages/chat/MarkdownView.jsx");
    let status = Finder::new()
        .root(sandbox.path())
        .lookup("src/pages/chat/ModalView.jsx")
        .unwrap();
    assert_eq!(
        status,
        Lookup::Vacant(sandbox.path().join("src/pages/chat/ModalView.jsx"))
    );
}

#[test]
fn ambiguous_parent_is_not_found() {
    let sandbox = Sandbox::new();
    sandbox.touch("a/shared/one.txt");
    sandbox.touch("b/shared/one.txt");
    let status = Finder::new()
        .root(sandbox.path())
        .lookup("shared/two.txt")
        .unwrap();
    assert_eq!(status, Lookup::NotFound);
}

#[test]
fn bare_name_without_parent_is_not_found() {
    let sandbox = Sandbox::new();
    let status = Finder::new()
        .root(sandbox.path())
        .lookup("missing-name.txt")
        .unwrap();
    assert_eq!(status, Lookup::NotFound);
}

#[test]
fn parent_hit_that_is_a_file_is_not_found() {
    let sandbox = Sandbox::new();
    // `src/utils` exists as a file, not a directory.
    sandbox.touch("src/utils");
    let status = Finder::new()
        .root(sandbox.path())
        .lookup("src/utils/blocks.rs")
        .unwrap();
    assert_eq!(status, Lookup::NotFound);
}

#[test]
fn level_joins_missing_dirs_to_existing_anchor() {
    let sandbox = Sandbox::new();
    sandbox.mkdir("src/pages");
    let missing = sandbox.path().join("src/pages/chat/components/NewFile.rs");
    let status = Finder::new()
        .root(sandbox.path())
        .level(2)
        .lookup(missing.to_str().unwrap())
        .unwrap();
    assert_eq!(status, Lookup::Vacant(missing));
}

#[test]
fn level_budget_exceeded_is_not_found() {
    let sandbox = Sandbox::new();
    sandbox.mkdir("src");
    // Three missing directories against a budget of two.
    let missing = sandbox.path().join("src/a/b/c/NewFile.rs");
    let status = Finder::new()
        .root(sandbox.path())
        .level(2)
        .lookup(missing.to_str().unwrap())
        .unwrap();
    assert_eq!(status, Lookup::NotFound);
}

#[test]
fn level_zero_keeps_strict_contract() {
    let sandbox = Sandbox::new();
    sandbox.mkdir("src");
    let missing = sandbox.path().join("src/pages/NewFile.rs");
    let status = Finder::new()
        .root(sandbox.path())
        .lookup(missing.to_str().unwrap())
        .unwrap();
    assert_eq!(status, Lookup::NotFound);
}

#[test]
fn level_walk_stops_at_file_in_the_way() {
    let sandbox = Sandbox::new();
    // `src/pages` exists as a file: the tail is not built through it.
    sandbox.touch("src/pages");
    let missing = sandbox.path().join("src/pages/chat/NewFile.rs");
    let status = Finder::new()
        .root(sandbox.path())
        .level(3)
        .lookup(missing.to_str().unwrap())
        .unwrap();
    assert_eq!(status, Lookup::NotFound);
}

#[test]
fn level_resolves_relative_target_through_missing_dirs() {
    let sandbox = Sandbox::new();
    sandbox.mkdir("src/pages");
    let status = Finder::new()
        .root(sandbox.path())
        .level(2)
        .lookup("src/pages/chat/NewFile.rs")
        .unwrap();
    assert_eq!(
        status,
        Lookup::Vacant(sandbox.path().join("src/pages/chat/NewFile.rs"))
    );
}

#[test]
fn level_walk_stops_at_ambiguous_ancestor() {
    let sandbox = Sandbox::new();
    sandbox.touch("a/shared/one.txt");
    sandbox.touch("b/shared/one.txt");
    // Two `shared` candidates block the climb even with budget left.
    let status = Finder::new()
        .root(sandbox.path())
        .level(3)
        .lookup("shared/two.txt")
        .unwrap();
    assert_eq!(status, Lookup::NotFound);
}

#[test]
fn filesystem_root_never_anchors() {
    // Every ancestor is missing: the walk reaches `/`, which carries
    // no components of its own and cannot anchor.
    let status = Finder::new()
        .level(3)
        .lookup("/definitely-missing-spotpath-root-anchor/one.txt")
        .unwrap();
    assert_eq!(status, Lookup::NotFound);
}
