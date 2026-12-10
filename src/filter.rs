// SPDX-FileCopyrightText: 2026 Vitaliy Zarubin <keygenqt@yandex.ru>
// SPDX-License-Identifier: Apache-2.0

//! Match contract for candidate paths: root prefix and target suffix,
//! both compared by path components, not by raw strings.

use std::path::Path;

/// The candidate lies under the root and ends with the target; both
/// checks are component-based — `aXsrc/pages` does not match `src/pages`.
pub(crate) fn matches(path: &Path, root: &Path, target: &Path) -> bool {
    path.starts_with(root) && path.ends_with(target)
}

/// Index results only: a match that still exists on disk. Index
/// databases lag behind deletions, stale entries are dropped here.
pub(crate) fn matches_existing(path: &Path, root: &Path, target: &Path) -> bool {
    matches(path, root, target) && path.exists()
}
