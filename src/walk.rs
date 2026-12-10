// SPDX-FileCopyrightText: 2026 Vitaliy Zarubin <keygenqt@yandex.ru>
// SPDX-License-Identifier: Apache-2.0

//! Fallback walk stage: parallel traversal when the index stage
//! returned nothing. Respects the standard `ignore` filters — gitignore,
//! `.git`, hidden entries — and prunes top-level cache directories when
//! the root is `$HOME`.

use crate::filter;
use ignore::WalkState;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

/// Walks the root for paths matching the target, at most `max_results`;
/// all threads quit as soon as the quota is reached.
pub(crate) fn search(
    root: &Path,
    target: &Path,
    ignore_hidden: bool,
    max_results: usize,
) -> Vec<PathBuf> {
    let mut builder = ignore::WalkBuilder::new(root);
    builder.hidden(ignore_hidden);
    if let Some(skip) = skip_top_dirs(root) {
        let walk_root = root.to_path_buf();
        builder.filter_entry(move |entry| {
            let mut components = entry.path().strip_prefix(&walk_root).unwrap().components();
            match (components.next(), components.next()) {
                (Some(Component::Normal(name)), None) => {
                    !skip.contains(&name.to_string_lossy().as_ref())
                }
                _ => true,
            }
        });
    }

    let found = Arc::new(AtomicUsize::new(0));
    let paths = Arc::new(Mutex::new(Vec::new()));
    let walk_root = root.to_path_buf();
    let walk_target = target.to_path_buf();
    builder.build_parallel().run(|| {
        let found = Arc::clone(&found);
        let paths = Arc::clone(&paths);
        let root = walk_root.clone();
        let target = walk_target.clone();
        Box::new(move |result| {
            let Ok(entry) = result else {
                return WalkState::Continue;
            };
            if !filter::matches(entry.path(), &root, &target) {
                return WalkState::Continue;
            }
            let count = found.fetch_add(1, Ordering::Relaxed) + 1;
            paths.lock().unwrap().push(entry.path().to_path_buf());
            if count >= max_results {
                WalkState::Quit
            } else {
                WalkState::Continue
            }
        })
    });
    Arc::try_unwrap(paths).unwrap().into_inner().unwrap()
}

/// The walk prunes cache dirs only when the root is `$HOME` itself;
/// canonicalized comparison survives symlinked roots.
fn is_home_root(root: &Path) -> bool {
    let Ok(home) = std::env::var("HOME") else {
        return false;
    };
    match (root.canonicalize(), Path::new(&home).canonicalize()) {
        (Ok(root), Ok(home)) => root == home,
        _ => root == Path::new(&home),
    }
}

#[allow(unused)]
fn skip_top_dirs(root: &Path) -> Option<&'static [&'static str]> {
    if !is_home_root(root) {
        return None;
    }
    #[cfg(target_os = "macos")]
    return Some(crate::constants::MACOS_SKIP_TOP_DIRS);

    #[cfg(target_os = "linux")]
    return Some(crate::constants::LINUX_SKIP_TOP_DIRS);

    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    return None;
}
