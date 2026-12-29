# Changelog

All notable changes to `ledvar-snapshot-hash` are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/). This project uses pre-1.0 SemVer (`0.y.z`): the
**minor** bumps for features or breaking changes, the **patch** for fixes.

## [0.1.2] — 2026-12-29

### Fixed
- **The `LICENSE` file is now the verbatim text of the Apache License 2.0. This is not a change of
  licence.** This crate has been under the Apache License 2.0 since the first release, and
  `Cargo.toml`, the README and `NOTICE` have said so all along. The `LICENSE` file, though, was not
  a faithful copy of that licence: several clauses were worded differently from the official text.
  It is now the official text, byte for byte, as published at
  <https://www.apache.org/licenses/LICENSE-2.0.txt> (SHA-256
  `cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30`). The copyright notice is where
  it has always been, in `NOTICE`. Versions published before this one carry the earlier file; they
  are offered under the Apache License 2.0 all the same.

## [0.1.1] — 2026-12-28

### Changed
- **`HASHES.md` is now in English, and so are the golden vectors.** It is the normative recipe — it
  says any implementation, in any language, must reproduce the vectors byte for byte — yet it was
  written in Portuguese while every document that points at it (README, CONTRIBUTING, SECURITY, the
  crate docs) is in English. It ships inside the published crate, so an implementer outside Portuguese
  could not read the very thing they were told to conform to. The Portuguese text moves to
  `HASHES-ptbr.md`, the unpublished review mirror.
- **The worked vector's label changed** from `"credenciais do backup"` to `"backup credentials"`, and
  the astral-ordering example's key from `"controle"` to `"control"`. Because a label participates in
  `record_hash`, this moves two published values:

  | | before | after |
  |---|---|---|
  | `L₂` | `b6f9fe48…773a` | `6678e8ec…7d24` |
  | `record_hash` | `c5509ddb…b2d5` | `4f880db4…8ca6` |

  `snapshot_hash` is **unchanged** (`a522575a…2592`) — labels are not content, which is exactly the
  separation the vector exists to demonstrate. **The recipe itself did not change**: same algorithm,
  same rules, same canonical forms. Only the example's input changed, so its output did too.
- **Node ordering is now a total order.** Sorting by `identity_key` alone was already deterministic in
  practice — `validate` refuses duplicate paths, so no two nodes can share one — but that left the
  determinism of a published hash contract depending on an invariant enforced in another crate.
  Comparing the whole line removes the dependency. **No hash changed**: the golden vectors are
  identical, because the orders coincide whenever identity_keys are unique.
- `Cargo.lock` refreshed. It still pinned `serde` 1.0.229, a version since yanked from crates.io, and
  `ledvar-core` 0.1.0; it now resolves `serde` 1.0.230 and `ledvar-core` 0.1.1. The lockfile only
  drives this crate's own tests and CI — a dependent resolves its own — and every golden vector is
  unchanged under the new versions.

### Fixed
- **Removed the references a reader cannot follow.** The crate docs and `HASHES.md` cited internal
  decision records that are not published — three of them on the docs.rs front page. A published
  artifact should cite nothing its reader cannot open, so the reasoning each one carried is now stated
  inline, and the one that only pointed (the `target` format) states the rule itself. `SPEC.md` is
  public, so those references became links.
- **§2's escaping rule is now stated in full, and every clause of it is pinned.** The section says it
  is "identical to the protocol's `SPEC.md` §6.1", but the restatement dropped the part §6.1 spells
  out: the five controls with a two-character form (`\b` `\t` `\n` `\f` `\r`) take it, and only the
  rest take `\u00xx`. A reimplementation reading only this document would emit `\u0009` for a tab and
  produce a different `record_hash` for any label or ref holding one — which is not exotic text. The
  document now also says what is *not* escaped and is often escaped by accident: `/` and U+007F.
  The recipe was right in the code and incomplete on the page.
- The escaping vectors could not fail. The only control in them was U+0001, whose escape is `\u0001` —
  all digits — so nothing distinguished `\u001a` from `\u001A`, and no vector touched the
  two-character forms at all. The new test covers all five short forms, the lowercase hex letter, both
  ends of the escaped range, keys as well as values, `/`, U+007F and U+0020.

### Added
- A vector for **"no Unicode normalization"** (§2). The astral vector already caught *compatibility*
  normalization — NFKC would fold the `ﬀ` ligature — but nothing caught *canonical* normalization,
  which is the one a foreign implementation applies by accident: many stacks NFC-normalize strings on
  their way in or out of storage. Such an implementation agreed with us on the ligature and still
  produced the wrong hash for any accented text. The vector is precomposed `é` against `e` + combining
  acute: same word to a reader, different bytes to the machine, and they must hash differently.
- A vector for the **fixed-width line** (§4). The document claims a change stays inside its own 64-char
  slice — which is what makes "compare the slices to see which field moved" work — and that a value of
  any size or shape is digested before it is concatenated. Both were prose. The test now pins that a
  label edit moves the third slice and only the third, that a 10 kB or structurally hostile value still
  yields a 256-char line, and that the same string carried as a label and as a ref stays two different
  facts.
- A test pinning that **snapshot metadata reaches neither hash**. The crate documented it, but nothing
  verified it — those fields existed only as fixture values, never varied. It is the invariant the
  storage model rests on: `record_hash` is the write-on-change dedup key, so if `timestamp`
  participated, every collection cycle would produce a "new" record and the ledger would grow forever
  while nothing changed — a failure that looks exactly like normal operation.
- Its complements, so the test above cannot be satisfied by a hash that ignores everything: a content
  change, and a node appearing or disappearing, must move both hashes.
- A test pinning the two digests `HASHES.md` §6 declares frozen (`SHA256("{}")` and `SHA256("[]")`).
  The canonical *forms* were pinned; their digests — the values another implementation actually
  compares against — were not.
- CI — a `registry-only` job refuses a change in which any dependency comes from somewhere other
  than crates.io: a sibling directory, a git URL or a `[patch]`. It asks Cargo where each dependency
  is actually resolved from, so `Cargo.toml` and `Cargo.lock` are both covered. `main` is reached only
  through a pull request, so nothing that builds only on one machine can land there.
- **A release page for every version, and a release that cannot be done out of order.** A `release`
  workflow runs on a `v*` tag and drafts the GitHub release page from this file. It refuses unless
  the tagged commit is on `main`, the tag is the version in `Cargo.toml`, the changelog section
  exists, is dated and has every entry under a heading, and the version is already on crates.io. The steps are written in
  `RELEASING.md`.

## [0.1.0] — 2026-08-22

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
