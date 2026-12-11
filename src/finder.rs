// SPDX-FileCopyrightText: 2026 Vitaliy Zarubin <keygenqt@yandex.ru>
// SPDX-License-Identifier: Apache-2.0

//! The search cascade: normalization fast path → system index →
//! fallback walk. The `Finder` builder holds the options; the free
//! functions are the one-liner entry points.

use crate::error::SpotpathError;
use crate::lookup::Lookup;
use crate::{index, normalize, walk};
use std::path::{Path, PathBuf};

/// Searches for a partial path in `$HOME`, returns all matches.
pub fn find(partial: &str) -> Result<Vec<PathBuf>, SpotpathError> {
    Finder::new().find(partial)
}

/// Searches for a partial path in `$HOME`, stops at the first match.
/// Searches for a partial path in `$HOME`, stops at the first match.
pub fn find_first(partial: &str) -> Result<Option<PathBuf>, SpotpathError> {
    Ok(Finder::new()
        .max_results(1)
        .find(partial)?
        .into_iter()
        .next())
}

/// Resolves a partial path in `$HOME` to its on-disk status: existing
/// matches, a vacant slot in an existing directory, or nothing
/// definite.
pub fn lookup(partial: &str) -> Result<Lookup, SpotpathError> {
    Finder::new().lookup(partial)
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
            normalize::Target::Partial(target) => self.cascade(&target, self.max_results),
        }
    }

    /// Resolves the input to its on-disk status: an existing entry
    /// or search hits are `Found`, an entry whose parent directory
    /// is found is `Vacant`, the rest is `NotFound`.
    pub fn lookup(&self, partial: &str) -> Result<Lookup, SpotpathError> {
        match normalize::normalize_target(partial)? {
            normalize::Target::Absolute(path) => Ok(Lookup::Found(vec![path])),
            // An absent absolute input skips the search — the parent
            // directory decides between vacant and not found.
            normalize::Target::Partial(path) if path.is_absolute() => Ok(self.lookup_absent(&path)),
            normalize::Target::Partial(path) => self.lookup_partial(&path),
        }
    }

    /// Index stage first; the walk stage only on an empty index
    /// result, every stage capped by the given quota.
    fn cascade(&self, target: &Path, max_results: usize) -> Result<Vec<PathBuf>, SpotpathError> {
        let root = self.resolve_root()?;
        let mut paths = index::search(&root, target);
        if paths.is_empty() && self.fallback_walk {
            paths = walk::search(&root, target, self.ignore_hidden, max_results);
        }
        paths.truncate(max_results);
        Ok(paths)
    }

    /// The two-stat fast path for an absent absolute input: no
    /// system utilities, the parent directory decides.
    fn lookup_absent(&self, path: &Path) -> Lookup {
        // A `..` tail has no entry name — resolve to not found.
        if path.file_name().is_none() {
            return Lookup::NotFound;
        }
        match path.parent() {
            Some(parent) if parent.is_dir() => Lookup::Vacant(path.to_path_buf()),
            _ => Lookup::NotFound,
        }
    }

    /// The relative stages: the entry first, then its parent
    /// directory; each stage is capped at two candidates.
    fn lookup_partial(&self, path: &Path) -> Result<Lookup, SpotpathError> {
        let hits = self.cascade(path, 2)?;
        if !hits.is_empty() {
            return Ok(Lookup::Found(hits));
        }
        // A bare name has no directory stage; a `..` tail has no
        // entry name — both resolve to not found.
        let Some(name) = path.file_name() else {
            return Ok(Lookup::NotFound);
        };
        let Some(parent) = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        else {
            return Ok(Lookup::NotFound);
        };
        match self.cascade(parent, 2)?.as_slice() {
            [dir] if dir.is_dir() => Ok(Lookup::Vacant(dir.join(name))),
            _ => Ok(Lookup::NotFound),
        }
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
