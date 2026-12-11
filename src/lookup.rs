// SPDX-FileCopyrightText: 2026 Vitaliy Zarubin <keygenqt@yandex.ru>
// SPDX-License-Identifier: Apache-2.0

//! The lookup outcome contract: where a path points on disk.

use std::path::PathBuf;

/// The outcome of a lookup.
///
/// The search stages never collect more than two matches — lookup
/// distinguishes zero, one and many; enumeration is `find`'s job.
#[derive(Debug, PartialEq, Eq)]
pub enum Lookup {
    /// Existing matches: the exact absolute input or search hits,
    /// at most two — one is unambiguous, two is ambiguous.
    Found(Vec<PathBuf>),
    /// The entry is absent, but exactly one existing directory
    /// matches its parent path — the joined location.
    Vacant(PathBuf),
    /// Neither the entry nor an unambiguous location exists.
    NotFound,
}
