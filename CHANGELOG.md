# Changelog

All notable changes to `ledvar-snapshot-hash` are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/). This project uses pre-1.0 SemVer (`0.y.z`): the
**minor** bumps for features or breaking changes, the **patch** for fixes.

## [0.1.0] — unreleased
<!-- Set the release date here on the day it is published. -->

First release: the Ledvar ecosystem's set-level snapshot hashing.

### Added
- `record_hash(&Snapshot)` and `snapshot_hash(&Snapshot)` — the two set-level hashes over the frozen
  protocol. `record_hash` covers the full fact (identity + content + labels + refs) and is the dedup
  key plus the seal a collector writes into `fingerprint`; `snapshot_hash` covers content only and
  feeds the drift timeline.
- `canonical_labels` / `canonical_refs` — the SPEC §6.1 canonical forms for the non-protocol fields
  (UTF-8, code-point ordering, minimal lowercase escaping, no Unicode normalization; refs as a set).
- The byte-for-byte recipe frozen in `HASHES.md`, with golden vectors in `tests/golden.rs` (the worked
  example, the empty tree, the minimal node, astral labels, refs-as-a-set, and ill-formed refusal) —
  reproducible byte-for-byte by any implementation in any language.
- Validation-first: ill-formed input is refused with an error, never hashed (SPEC §9).
- `#![forbid(unsafe_code)]`; dependencies are `ledvar-core` + `sha2` only.

### Design decisions
- **Ecosystem, not protocol:** the protocol defines only per-node hashes; these set-level hashes are an
  ecosystem convention, kept out of `ledvar-core` so another ecosystem on the same protocol stays
  conformant.
- **Two hashes, two questions:** content-only `snapshot_hash` isolates drift; the full `record_hash` is
  the dedup key, so a labels/refs change makes a new record without being falsely reported as drift.
- **MSRV: Rust 1.96**, edition 2024.
