// SPDX-FileCopyrightText: 2026 Vitaliy Zarubin <keygenqt@yandex.ru>
// SPDX-License-Identifier: Apache-2.0

//! spotpath — file lookup by partial path.
//! Resolves a partial path through the OS index first, with a parallel
//! walk as the fallback stage.
//!
//! # Quick start
//!
//! ```rust,ignore
//! use spotpath::{find, find_first, lookup, Finder};
//!
//! // All matches under $HOME
//! let paths = find("src/pages/chat/components/MarkdownView.jsx")?;
//!
//! // Only the first match
//! let first = find_first("src/pages/chat/components/MarkdownView.jsx")?;
//!
//! // On-disk status: existing matches, a vacant slot, or nothing
//! let status = lookup("src/pages/chat/components/MarkdownView.jsx")?;
//!
//! // Builder: explicit root and limits
//! let paths = Finder::new()
//!     .root("/Users/keygenqt/Documents/Github")
//!     .fallback_walk(true)
//!     .ignore_hidden(true)
//!     .max_results(1)
//!     .find("src/pages/chat/components/MarkdownView.jsx")?;
//! ```
//!
//! # Cascade
//!
//! 1. An input that is already an existing absolute path returns
//!    directly, no search.
//! 2. The system index stage: Spotlight on macOS; plocate/locate and
//!    the desktop indexers on Linux. Unavailable or empty results are
//!    not errors.
//! 3. The fallback walk: a parallel traversal that skips gitignored
//!    and hidden entries and prunes the top-level cache directories
//!    when the root is `$HOME`.
//!
//! # Layout
//!
//! - `constants` — fallback walk skip lists, per-OS.
//! - `error` — the failure contract.
//! - `filter` — the match contract for candidate paths.
//! - `finder` — the `Finder` builder and the search cascade.
//! - `index` — the system index stage backends.
//! - `lookup` — the lookup outcome: existing matches, a vacant slot, not found.
//! - `normalize` — input normalization and the fast path.
//! - `walk` — the fallback walk stage.

mod constants;
mod error;
mod filter;
mod finder;
mod index;
mod lookup;
mod normalize;
mod walk;

pub use error::SpotpathError;
pub use finder::Finder;
pub use finder::find;
pub use finder::find_first;
pub use finder::lookup;
pub use lookup::Lookup;
