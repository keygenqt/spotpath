// SPDX-FileCopyrightText: 2026 Vitaliy Zarubin <keygenqt@yandex.ru>
// SPDX-License-Identifier: Apache-2.0

//! Linux index backends: the `plocate`/`locate` database first, then
//! the desktop indexers `localsearch`/`tracker3` and `baloosearch`.
//! The first tool with results wins; any spawn or status failure is
//! an empty result — the fallback walk takes over.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Runs the indexer chain and returns raw tool output; the root and
/// suffix filters live in the caller — both indexers are global
/// databases, the root stays unused here.
pub(crate) fn search(_root: &Path, target: &Path) -> Vec<PathBuf> {
    // Database indexers: substring match over the full stored path —
    // the whole target narrows the query, the suffix filter finishes.
    let pattern = target.to_string_lossy().into_owned();
    if pattern.is_empty() {
        return Vec::new();
    }
    for binary in ["plocate", "locate"] {
        let paths = spawn_paths(binary, &[pattern.as_str()]);
        if !paths.is_empty() {
            return paths;
        }
    }

    // Desktop indexers: basename match, like Spotlight — the suffix
    // filter narrows the result.
    let name = target
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    if name.is_empty() {
        return Vec::new();
    }
    for binary in ["localsearch", "tracker3"] {
        let paths = spawn_paths(binary, &["search", "-f", name.as_str()]);
        if !paths.is_empty() {
            return paths;
        }
    }
    spawn_paths("baloosearch", &["-f", name.as_str()])
}

/// Runs a tool and parses stdout lines as paths; a missing binary or
/// non-zero exit degrades to an empty result.
fn spawn_paths(binary: &str, args: &[&str]) -> Vec<PathBuf> {
    let Ok(output) = Command::new(binary).args(args).output() else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(PathBuf::from)
        .collect()
}
