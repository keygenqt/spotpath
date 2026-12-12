// SPDX-FileCopyrightText: 2026 Vitaliy Zarubin <keygenqt@yandex.ru>
// SPDX-License-Identifier: Apache-2.0

//! The search cascade: normalization fast path → system index →
//! fallback walk. The `Finder` builder holds the options; the free
//! functions are the one-liner entry points.

use crate::error::SpotpathError;
use crate::lookup::Lookup;
use crate::{index, normalize, walk};
use std::path::{Component, Path, PathBuf};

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
    level: usize,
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
            level: 0,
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

    /// Allows up to `level` trailing directories of the path to be
    /// missing: the nearest existing ancestor directory anchors the
    /// vacant slot. Zero keeps the strict parent-only contract.
    pub fn level(mut self, level: usize) -> Self {
        self.level = level;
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
    /// or search hits are `Found`, an entry whose nearest existing
    /// ancestor directory (at most `level` directories skipped) is
    /// unambiguous is `Vacant`, the rest is `NotFound`.
    pub fn lookup(&self, partial: &str) -> Result<Lookup, SpotpathError> {
        match normalize::normalize_target(partial)? {
            normalize::Target::Absolute(path) => Ok(Lookup::Found(vec![path])),
            // An absent absolute input skips the search — the
            // ancestor walk decides between vacant and not found.
            normalize::Target::Partial(path) if path.is_absolute() => self.lookup_absent(&path),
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

    /// The stat walk for an absent absolute input: no system
    /// utilities, every candidate is a stat, the nearest existing
    /// ancestor directory anchors.
    fn lookup_absent(&self, path: &Path) -> Result<Lookup, SpotpathError> {
        // A `..` tail has no entry name — resolve to not found.
        if path.file_name().is_none() {
            return Ok(Lookup::NotFound);
        }
        self.walk_up(path, &|candidate| {
            if candidate.is_dir() {
                Ok(Ancestor::Anchor(candidate.to_path_buf()))
            } else if candidate.exists() {
                // a file in the way: the tail is not built through it
                Ok(Ancestor::Blocked)
            } else {
                Ok(Ancestor::Absent)
            }
        })
    }

    /// The relative stages: the entry first, then the ancestor
    /// walk; each stage is capped at two candidates.
    fn lookup_partial(&self, path: &Path) -> Result<Lookup, SpotpathError> {
        let hits = self.cascade(path, 2)?;
        if !hits.is_empty() {
            return Ok(Lookup::Found(hits));
        }
        // A bare name has no directory stage; a `..` tail has no
        // entry name — both resolve to not found.
        if path.file_name().is_none() {
            return Ok(Lookup::NotFound);
        }
        if path
            .parent()
            .is_none_or(|parent| parent.as_os_str().is_empty())
        {
            return Ok(Lookup::NotFound);
        }
        // The verdict per candidate mirrors the absolute stage: one
        // directory anchors, a file or a pair stops the walk.
        self.walk_up(path, &|candidate| {
            Ok(match self.cascade(candidate, 2)?.as_slice() {
                [dir] if dir.is_dir() => Ancestor::Anchor(dir.clone()),
                [_, ..] => Ancestor::Blocked,
                [] => Ancestor::Absent,
            })
        })
    }

    /// The ancestor walk shared by both lookup stages: the nearest
    /// existing ancestor directory anchors the vacant slot, at most
    /// `level` trailing directories skipped. A blocked candidate
    /// stops the walk — nothing above a file or a pair helps; the
    /// filesystem root never anchors.
    fn walk_up(
        &self,
        path: &Path,
        resolve: &dyn Fn(&Path) -> Result<Ancestor, SpotpathError>,
    ) -> Result<Lookup, SpotpathError> {
        let mut skipped = 0usize;
        let mut cursor = path.parent();
        while let Some(parent) = cursor {
            // the filesystem root and the empty path have no
            // components of their own — neither anchors the climb
            if !has_own_components(parent) {
                return Ok(Lookup::NotFound);
            }
            // the budget is spent: no candidate above it helps either
            if skipped > self.level {
                return Ok(Lookup::NotFound);
            }
            match resolve(parent)? {
                Ancestor::Anchor(dir) => {
                    // the candidates come from the parent chain, the
                    // tail is the path behind the anchor
                    return Ok(match path.strip_prefix(parent) {
                        Ok(tail) => Lookup::Vacant(dir.join(tail)),
                        Err(_) => Lookup::NotFound,
                    });
                }
                Ancestor::Blocked => return Ok(Lookup::NotFound),
                Ancestor::Absent => {
                    skipped += 1;
                    cursor = parent.parent();
                }
            }
        }
        Ok(Lookup::NotFound)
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

/// The verdict on one ancestor candidate of the climb.
enum Ancestor {
    /// Exactly one existing directory — the walk anchors here.
    Anchor(PathBuf),
    /// An existing file or an ambiguous resolution — nothing above
    /// it helps, the walk stops.
    Blocked,
    /// Nothing on disk — the walk continues upward.
    Absent,
}

/// The path carries at least one component of its own: the
/// filesystem root and the empty path have none — neither anchors
/// the climb.
fn has_own_components(path: &Path) -> bool {
    path.components()
        .any(|component| matches!(component, Component::Normal(_)))
}

/// The default finder options.
impl Default for Finder {
    fn default() -> Self {
        Self::new()
    }
}
