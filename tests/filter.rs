// SPDX-FileCopyrightText: 2026 Vitaliy Zarubin <keygenqt@yandex.ru>
// SPDX-License-Identifier: Apache-2.0

//! Match contract: component-based suffix matching and root scoping.

mod common;

use common::Sandbox;
use spotpath::Finder;

#[test]
fn suffix_matches_by_components_not_bytes() {
    let sandbox = Sandbox::new();
    // `xsrc/pages/data.txt` ends with the bytes of the target, but
    // not with its component sequence.
    sandbox.touch("xsrc/pages/data.txt");
    let paths = Finder::new()
        .root(sandbox.path())
        .find("src/pages/data.txt")
        .unwrap();
    assert!(paths.is_empty());
}

#[test]
fn results_are_scoped_to_the_root() {
    let a = Sandbox::new();
    let b = Sandbox::new();
    let in_a = a.touch("x/report.txt");
    b.touch("x/report.txt");
    let paths = Finder::new().root(a.path()).find("x/report.txt").unwrap();
    assert_eq!(paths, vec![in_a]);
}

#[test]
fn suffix_narrows_basename_matches() {
    let sandbox = Sandbox::new();
    let target = sandbox.touch("src/pages/chat/MarkdownView.jsx");
    sandbox.touch("lib/widgets/MarkdownView.jsx");
    let paths = Finder::new()
        .root(sandbox.path())
        .find("src/pages/chat/MarkdownView.jsx")
        .unwrap();
    assert_eq!(paths, vec![target]);
}
