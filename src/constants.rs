// SPDX-FileCopyrightText: 2026 Vitaliy Zarubin <keygenqt@yandex.ru>
// SPDX-License-Identifier: Apache-2.0

//! Cross-module constants: fallback walk skip lists, per-OS.

/// Top-level directories skipped by the fallback walk on macOS when
/// the root is `$HOME` — caches with millions of files.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_SKIP_TOP_DIRS: &[&str] = &["Library"];

/// Top-level hidden directories skipped by the fallback walk on Linux
/// when the root is `$HOME` — caches and toolchain dirs.
#[cfg(target_os = "linux")]
pub(crate) const LINUX_SKIP_TOP_DIRS: &[&str] = &[".cache", ".local", ".cargo", ".rustup", ".npm"];
