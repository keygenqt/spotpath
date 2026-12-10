// SPDX-FileCopyrightText: 2026 Vitaliy Zarubin <keygenqt@yandex.ru>
// SPDX-License-Identifier: Apache-2.0

//! Normalization contract: invalid inputs, the fast path for an
//! existing absolute input, cleanup of `./` and repeated slashes.

mod common;

use common::Sandbox;
use spotpath::{Finder, SpotpathError};

#[test]
fn empty_input_is_invalid() {
    assert!(matches!(
        Finder::new().find(""),
        Err(SpotpathError::InvalidPath(_))
    ));
}

#[test]
fn whitespace_input_is_invalid() {
    assert!(matches!(
        Finder::new().find("   "),
        Err(SpotpathError::InvalidPath(_))
    ));
}

#[test]
fn dot_input_is_invalid() {
    assert!(matches!(
        Finder::new().find("."),
        Err(SpotpathError::InvalidPath(_))
    ));
}

#[test]
fn existing_absolute_input_returns_directly() {
    let sandbox = Sandbox::new();
    let file = sandbox.touch("src/pages/MarkdownView.jsx");
    // The fast path ignores the search, so a missing root is irrelevant.
    let paths = Finder::new()
        .root("/definitely/missing/root")
        .find(file.to_str().unwrap())
        .unwrap();
    assert_eq!(paths, vec![file]);
}

#[test]
fn missing_absolute_input_falls_into_cascade() {
    let sandbox = Sandbox::new();
    let missing = sandbox.path().join("nope/deep/file.txt");
    let paths = Finder::new()
        .root(sandbox.path())
        .find(missing.to_str().unwrap())
        .unwrap();
    assert!(paths.is_empty());
}

#[test]
fn messy_relative_input_is_cleaned() {
    let sandbox = Sandbox::new();
    let file = sandbox.touch("src/pages/MarkdownView.jsx");
    let paths = Finder::new()
        .root(sandbox.path())
        .find("./src//pages/MarkdownView.jsx/")
        .unwrap();
    assert_eq!(paths, vec![file]);
}
