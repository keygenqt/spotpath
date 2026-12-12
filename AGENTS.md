# AGENTS.md — spotpath

File lookup by partial path via OS indexes; rules of the crate.

## Project

The crate resolves a partial path into full paths. It is a public
crate: the public API is stable and changes deliberately.

The cascade: the fast path returns an existing absolute input
directly; the index stage queries the OS index (Spotlight via mdfind
on macOS; plocate/locate, then the desktop indexers on Linux); the
fallback walk via `ignore` runs only when the index stage returned
nothing. Index backends are dumb spawners: they return raw tool
output and never filter — orchestration and filtering live above
them.

The lookup contract: lookup resolves a partial path to its on-disk
status — `Found` for existing matches (capped at two, ambiguity is
the caller's decision), `Vacant` for an absent entry whose nearest
existing ancestor directory is unambiguous, `NotFound` otherwise.
An absent absolute input is decided by stat calls, no utilities; a
relative input searches the entry first, then its ancestors. The
`level` option caps how many trailing directories may be missing;
a file or an ambiguous resolution stops the climb, and the
filesystem root never anchors.

The layering logic: the finder owns the cascade, the options and
the lookup stages; lookup holds the outcome contract; filter holds
the match contract shared by both stages; normalize owns input
cleanup and the fast path; constants holds the per-OS skip lists
consumed by the walk.

## Invariants

- The public surface is the root lib.rs: `find`, `find_first`,
  `lookup`, `Finder`, `Lookup`, `SpotpathError`; modules are
  private, an item becomes public only through an explicit
  re-export.
- All failures funnel into `SpotpathError`, and the failure set is
  closed: an unavailable indexer, a failed spawn, a walk error
  degrade to an empty result and the next stage — the only errors
  are invalid input and a missing `$HOME` without an explicit root.
- The match contract is centralized in filter: root prefix and
  target suffix compared by path components; index results are
  additionally verified against the filesystem, walk results are
  never re-verified.
- Index backends query by basename or by the full target and never
  filter: narrowing to the partial path happens in the shared
  filter, root scoping included.
- The fallback walk prunes top-level cache directories only when
  the root is `$HOME`, compared canonicalized; the skip lists live
  in constants, gated per-OS.
- `max_results` is enforced by `WalkState::Quit` across all walk
  threads and by truncation over the index stage; zero clamps to
  one.
- Platform support is macOS and Linux through `cfg`; other
  platforms compile, the index stage returns empty, the walk still
  works.
- One file — one entity or one cohesive family; mod.rs holds only
  imports and a doc header with a `# Submodules` section — the
  single exception is index/mod.rs, which carries the platform
  dispatch; every file starts with an SPDX header.
- Tests live in the tests/ directory only, split by task into
  separate binaries; they go through the public API and never
  search the real `$HOME`; no `#[cfg(test)]` tests inside the
  crate.
