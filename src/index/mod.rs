// SPDX-FileCopyrightText: 2026 Vitaliy Zarubin <keygenqt@yandex.ru>
// SPDX-License-Identifier: Apache-2.0

//! System index stage of the cascade: query the OS index and return
//! candidate paths that still exist, lie under the root and end with
//! the target.
//!
//! # Submodules
//!
//! - `macos` — Spotlight via `mdfind`.
//! - `linux` — plocate/locate chain, then desktop indexers.

#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "linux")]
mod linux;

use crate::filter;
use std::path::{Path, PathBuf};

/// Queries the platform index and applies the match contract; on
/// platforms without an index stage the result is empty.
pub(crate) fn search(root: &Path, target: &Path) -> Vec<PathBuf> {
    index_search(root, target)
        .into_iter()
        .filter(|path| filter::matches_existing(path, root, target))
        .collect()
}

#[cfg(target_os = "macos")]
fn index_search(root: &Path, target: &Path) -> Vec<PathBuf> {
    macos::search(root, target)
}

#[cfg(target_os = "linux")]
fn index_search(root: &Path, target: &Path) -> Vec<PathBuf> {
    linux::search(root, target)
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn index_search(_root: &Path, _target: &Path) -> Vec<PathBuf> {
    Vec::new()
}
