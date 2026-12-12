# spotpath

Fast file lookup by partial path for Rust.

## Why

Finding a file by a partial path means scanning the disk or maintaining your own index database. Scanning is slow, a database goes stale and needs care.

The OS already maintains file indexes — Spotlight on macOS, plocate and desktop indexers on Linux. They answer in milliseconds.

spotpath queries those indexes first and walks the filesystem only when the indexes have nothing.

## What it does

- Resolves a partial path through the OS index first — milliseconds instead of a scan
- Zero-cost fast path: an input that is already an existing absolute path returns directly
- `lookup` status API: existing matches, a vacant slot in an existing directory, or nothing definite
- `lookup` never spawns utilities for an absent absolute input — decided by stat calls
- `Finder::level(n)` — a vacant slot anchors to the nearest existing ancestor directory, up to `n` trailing directories missing
- macOS: Spotlight via `mdfind`
- Linux: `plocate`/`locate`, then `localsearch`/`tracker3` (GNOME), then `baloosearch` (KDE)
- Fallback walk only when the index stage returns nothing — respects `.gitignore`, skips `.git` and hidden entries
- Prunes `~/Library` on macOS and `.cache`/`.local`/`.cargo` and friends on Linux when the root is `$HOME`
- Early exit: all walk threads stop as soon as `max_results` is reached
- Strict root scoping — index results outside the root are dropped
- Stale index entries verified against the filesystem before returning
- Component-based matching — `xsrc/pages` never matches `src/pages`

## Quick start

```bash
cargo add spotpath
```

```rust
use spotpath::{find, find_first, lookup, Finder};

// All matches under $HOME
let paths = find("src/pages/chat/components/MarkdownView.jsx").unwrap();

// Only the first match
let first = find_first("src/pages/chat/components/MarkdownView.jsx").unwrap();

// On-disk status: existing matches, a vacant slot, or nothing
let status = lookup("src/pages/chat/components/MarkdownView.jsx").unwrap();

// Builder: explicit root and limits
let paths = Finder::new()
    .root("/Users/keygenqt/Documents/Github")
    .fallback_walk(true)
    .ignore_hidden(true)
    .max_results(1)
    .find("src/pages/chat/components/MarkdownView.jsx")
    .unwrap();
```

## Cascade

1. **Fast path** — an existing absolute input returns directly, no search.
2. **Index stage** — the platform index query, results filtered by root prefix and target suffix. An unavailable or empty index is not an error.
3. **Fallback walk** — a parallel traversal with early exit, used only when the index stage found nothing.

## Lookup

`lookup` resolves a partial path to its on-disk status:

- `Found` — existing matches, capped at two; one is unambiguous, two is ambiguous
- `Vacant` — the entry is absent, but the nearest existing ancestor directory is unambiguous
- `NotFound` — neither the entry nor an unambiguous location exists

An absent absolute input is decided by stat calls — no system utilities. A relative input searches the entry first, then its ancestors.

By default only the parent directory may miss the entry. With `Finder::level(n)` up to `n` trailing directories of the path may be missing: the nearest existing ancestor directory anchors the vacant slot. A file or an ambiguous resolution on the way stops the climb — nothing above it helps — and the filesystem root never anchors.

| Platform | Index         | Tool                       |
| -------- | ------------- | -------------------------- |
| macOS    | Spotlight     | `mdfind`                   |
| Linux    | locate db     | `plocate`, `locate`        |
| Linux    | GNOME         | `localsearch`, `tracker3`  |
| Linux    | KDE           | `baloosearch`              |
| any      | fallback walk | parallel walk via `ignore` |
