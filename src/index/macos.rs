// SPDX-FileCopyrightText: 2026 Vitaliy Zarubin <keygenqt@yandex.ru>
// SPDX-License-Identifier: Apache-2.0

//! Spotlight backend: `mdfind -onlyin <root> -name <basename>`.
//! mdfind matches by basename only — a partial-path target narrows
//! down through the suffix filter in the caller.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Queries Spotlight for the target's basename; any spawn or status
/// failure is an empty result — the fallback walk takes over.
pub(crate) fn search(root: &Path, target: &Path) -> Vec<PathBuf> {
    let name = target
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    if name.is_empty() {
        return Vec::new();
    }
    let Ok(output) = Command::new("mdfind")
        .arg("-onlyin")
        .arg(root)
        .arg("-name")
        .arg(name)
        .output()
    else {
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
