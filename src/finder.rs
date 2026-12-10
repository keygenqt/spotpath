// SPDX-FileCopyrightText: 2026 Vitaliy Zarubin <keygenqt@yandex.ru>
// SPDX-License-Identifier: Apache-2.0

//! The search cascade: normalization fast path → system index →
//! fallback walk. The `Finder` builder holds the options; the free
//! functions are the one-liner entry points.

use crate::error::SpotpathError;
use crate::{index, normalize, walk};
use std::path::{Path, PathBuf};

/// Searches for a partial path in `$HOME`, returns all matches.
pub fn find(partial: &str) -> Result<Vec<PathBuf>, SpotpathError> {
    Finder::new().find(partial)
}

/// Searches for a partial path in `$HOME`, stops at the first match.
pub fn find_first(partial: &str) -> Result<Option<PathBuf>, SpotpathError> {
    Ok(Finder::new()
        .max_results(1)
        .find(partial)?
        .into_iter()
        .next())
}

/// Builder over the search options; defaults search all of `$HOME`
/// with the index stage first and the fallback walk allowed.
pub struct Finder {
    root: Option<PathBuf>,
    fallback_walk: bool,
    ignore_hidden: bool,
    max_results: usize,
}

impl Finder {
    /// The default finder: root `$HOME`, fallback walk allowed,
    /// hidden entries skipped, unlimited results.
    pub fn new() -> Self {
        Self {
            root: None,
            fallback_walk: true,
            ignore_hidden: true,
            max_results: usize::MAX,
        }
    }

    /// Searches under the given directory instead of `$HOME`.
    pub fn root(mut self, root: impl Into<PathBuf>) -> Self {
        self.root = Some(root.into());
        self
    }

    /// Allows the fallback walk when the index stage returns nothing.
    pub fn fallback_walk(mut self, fallback_walk: bool) -> Self {
        self.fallback_walk = fallback_walk;
        self
    }

    /// Skips hidden entries during the fallback walk.
    pub fn ignore_hidden(mut self, ignore_hidden: bool) -> Self {
        self.ignore_hidden = ignore_hidden;
        self
    }

    /// Stops the search as soon as the quota is reached.
    pub fn max_results(mut self, max_results: usize) -> Self {
        self.max_results = max_results.max(1);
        self
    }

    /// Runs the cascade: an existing absolute input returns directly,
    /// then the system index, then the fallback walk.
    pub fn find(&self, partial: &str) -> Result<Vec<PathBuf>, SpotpathError> {
        match normalize::normalize_target(partial)? {
            normalize::Target::Absolute(path) => Ok(vec![path]),
            normalize::Target::Partial(target) => self.cascade(&target),
        }
    }

    /// Index stage first; the walk stage only on an empty index
    /// result, every stage capped by `max_results`.
    fn cascade(&self, target: &Path) -> Result<Vec<PathBuf>, SpotpathError> {
        let root = self.resolve_root()?;
        let mut paths = index::search(&root, target);
        if paths.is_empty() && self.fallback_walk {
            paths = walk::search(&root, target, self.ignore_hidden, self.max_results);
        }
        paths.truncate(self.max_results);
        Ok(paths)
    }

    /// The explicit root or `$HOME`; a missing home is the only
    /// environment failure of the search.
    fn resolve_root(&self) -> Result<PathBuf, SpotpathError> {
        if let Some(root) = &self.root {
            return Ok(root.clone());
        }
        match std::env::var("HOME") {
            Ok(home) if !home.is_empty() => Ok(PathBuf::from(home)),
            _ => Err(SpotpathError::Home("$HOME is not set".into())),
        }
    }
}

/// The default finder options.
impl Default for Finder {
    fn default() -> Self {
        Self::new()
    }
}
