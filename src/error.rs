// SPDX-FileCopyrightText: 2026 Vitaliy Zarubin <keygenqt@yandex.ru>
// SPDX-License-Identifier: Apache-2.0

//! Error types for spotpath operations.

/// Errors that can occur during path lookup.
#[derive(Debug)]
pub enum SpotpathError {
    /// The partial path is empty after normalization.
    InvalidPath(String),
    /// The home directory cannot be determined and no explicit root is set.
    Home(String),
}

/// Human-readable error messages for path lookup.
impl std::fmt::Display for SpotpathError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SpotpathError::InvalidPath(e) => write!(f, "Invalid path - {}", e),
            SpotpathError::Home(e) => write!(f, "Home directory - {}", e),
        }
    }
}

/// Standard error trait — no wrapped source error.
impl std::error::Error for SpotpathError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        None
    }
}
