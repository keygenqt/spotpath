// SPDX-FileCopyrightText: 2026 Vitaliy Zarubin <keygenqt@yandex.ru>
// SPDX-License-Identifier: Apache-2.0

//! Test sandbox: a temp directory with on-demand file scaffolding.

#![allow(dead_code)]

use std::path::PathBuf;
use tempfile::TempDir;

/// An isolated root for the finder; cleanup happens on drop.
pub struct Sandbox {
    root: TempDir,
}

impl Sandbox {
    /// Creates an empty sandbox under the OS temp dir.
    pub fn new() -> Self {
        Self {
            root: TempDir::new().unwrap(),
        }
    }

    /// The sandbox root path.
    pub fn path(&self) -> PathBuf {
        self.root.path().to_path_buf()
    }

    /// Creates a file with parent dirs, returns its full path.
    pub fn touch(&self, rel: &str) -> PathBuf {
        let path = self.path().join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"").unwrap();
        path
    }

    /// Creates a directory chain, returns the full path.
    pub fn mkdir(&self, rel: &str) -> PathBuf {
        let path = self.path().join(rel);
        std::fs::create_dir_all(&path).unwrap();
        path
    }
}
