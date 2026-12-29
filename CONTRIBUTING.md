# Contributing to ledvar-snapshot-hash

`ledvar-snapshot-hash` is the shared set-level hashing convention for the
[Ledvar](https://github.com/ledvar/ledvar) ecosystem — the collector, the gateway, and any third-party
collector all compute these hashes and must agree byte-for-byte. The recipe is a **contract**, not an
implementation detail: two systems that disagree on a hash disagree about reality while both report
success.

## Before you start

- **A bug, a missing test, a clearer error, a faster path?** Send the PR.
- **A change that alters a hash?** That breaks every existing dedup key and hash-chain across the
  ecosystem — it is a coordinated migration, not a PR. Open an issue first. The layout is frozen in
  [`HASHES.md`](HASHES.md) for exactly this reason.
- **A change to the protocol's hashing** (`identity_key`/`content_hash`)? That belongs in the
  [protocol repository](https://github.com/ledvar/ledvar), not here — this crate follows it.
- **A new dependency?** Open an issue first. The crate is deliberately `ledvar-core` + `sha2` only.

## Getting set up

Stable Rust, **1.96+** (the MSRV). Pure Rust, no system dependencies — `cargo` fetches everything.

```bash
cargo test
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo audit
```

Run those before you push.

## The recipe is frozen

The byte layout in [`HASHES.md`](HASHES.md) is congealed: the per-node line is four fixed-width SHA-256
digests, nodes sorted by `identity_key`, no separators. Any change — a different order, an extra field,
a different canonicalisation — produces different hashes, which silently breaks dedup and the hash-chain
of every deployment. Treat the recipe as immutable; new behaviour goes in a new function, never in a
tweak to an existing hash.

## The golden vectors are the contract

[`tests/golden.rs`](tests/golden.rs) pins the exact hashes (the worked example, the empty tree, the
minimal node, the astral-label canonical form) so any drift breaks the build on purpose. When you touch
the code, the golden vectors must still hold; if you believe a vector is wrong, that is a change to the
frozen convention — open an issue, do not just edit the constant.

## Ill-formed input never reaches the hasher

Both `record_hash` and `snapshot_hash` validate the snapshot first (SPEC §9). Malformed input returns
an `Err`, never a hash. If you find a path where an ill-formed snapshot gets hashed, that is a security
issue — see [`SECURITY.md`](SECURITY.md), and do not open a public issue.

## Tests

Every change comes with tests: the happy path, the golden vectors (the exact bytes), and the hostile
half — an ill-formed snapshot must be refused, a hostile label/ref value must be digested before it
reaches the concatenation, never break the fixed-width line. The second half is the one people forget.

## Pull requests

Work on a branch, open a PR against `main`, keep the diff to one idea. Every job of the gate must be
green: `check` (fmt, clippy, tests), `msrv`, `registry-only` and `audit`. No CLA, no sign-off ritual.

Cutting a version is a separate matter, and its steps are written in [`RELEASING.md`](RELEASING.md).

## License

By contributing, you agree that your contribution is licensed under **Apache-2.0**
([`LICENSE`](LICENSE)). You keep your copyright; nothing is assigned to anyone.
