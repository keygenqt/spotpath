// SPDX-FileCopyrightText: 2026 Vitaliy Zarubin <keygenqt@yandex.ru>
// SPDX-License-Identifier: Apache-2.0

//! Input normalization: slash cleanup, `./` stripping, and the 0 ms
//! fast path for an input that is already an existing absolute path.

use crate::error::SpotpathError;
use std::path::{Component, PathBuf};

/// The normalized input for the search cascade.
pub(crate) enum Target {
    /// The input is an existing absolute path — return it directly.
    Absolute(PathBuf),
    /// Clean partial path to search for by index and fallback walk.
    Partial(PathBuf),
}

/// Normalizes the user input into a search target; an empty result
/// after cleanup is the only normalization failure.
pub(crate) fn normalize_target(input: &str) -> Result<Target, SpotpathError> {
    let path: PathBuf = clean(input);
    if path.as_os_str().is_empty() {
        return Err(SpotpathError::InvalidPath(input.to_string()));
    }
    if path.is_absolute() && path.exists() {
        // A failed stat proves nothing — the cascade takes over.
        Ok(Target::Absolute(path))
    } else {
        Ok(Target::Partial(path))
    }
}

/// Trims, unifies slashes, collapses repeats, strips `./` markers:
/// `./src//pages/` → `src/pages`; absoluteness is preserved.
fn clean(input: &str) -> PathBuf {
    PathBuf::from(input.trim().replace('\\', "/"))
        .components()
        .filter(|component| !matches!(component, Component::CurDir))
        .collect()
}
