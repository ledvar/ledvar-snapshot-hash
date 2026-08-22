<p align="center">
  <img src="assets/ledvar-256.png" alt="Ledvar" width="88">
</p>

# ledvar-snapshot-hash

> The Ledvar ecosystem's set-level snapshot hashing — `record_hash` (dedup key + fingerprint seal) and `snapshot_hash` (drift) over the frozen protocol.

**Documentation:** [ledvar.org](https://ledvar.org)

`ledvar-snapshot-hash` turns a whole Ledvar snapshot into its two canonical set-level hashes. It is an
**ecosystem convention, not part of the protocol**: the protocol crate
[`ledvar-core`](https://github.com/ledvar/ledvar-rs) defines only the per-node hashes (`identity_key`,
`content_hash`); another implementation of the protocol may share none of this and stays conformant.
This crate is the shared, golden-tested reference every layer computes against — the collector (writes
`record_hash` into a snapshot's `fingerprint`), the gateway (recomputes to verify the seal and derives
the dedup/drift columns), and a third-party collector reproducing the layout in any language.

- **Two hashes, two questions** — `record_hash` = *"did the record change?"* (dedup + seal),
  `snapshot_hash` = *"did the machine change?"* (drift). See the table below.
- **Frozen, golden-tested layout** — the byte recipe lives in [`HASHES.md`](HASHES.md); changing it
  breaks every existing dedup key and hash-chain, so it moves only under a coordinated migration.
- **Dependency-light** (`ledvar-core` + `sha2`), `#![forbid(unsafe_code)]`. Ill-formed input is an
  error, never a hash (SPEC §9).

## The two hashes

| Hash | Covers | Answers | Used for |
|---|---|---|---|
| `snapshot_hash` | each node's `content` only | *did the machine change?* | the DRIFT timeline |
| `record_hash` | the full fact — identity + content + labels + refs | *did the record change?* | the DEDUP key, and the seal the collector writes into `fingerprint` |

Snapshot metadata (`timestamp`, `origin_id`, `provider_name`, `fingerprint`, snapshot `labels`) is in
**neither** hash — otherwise every collection would look like a new record and write-on-change dedup
would die.

## The recipe (frozen)

```
line(node)    = identity_key ‖ content_hash ‖ SHA256(canonical(labels)) ‖ SHA256(canonical(refs))
snapshot_hash = SHA256( concat_over_nodes( identity_key ‖ content_hash ) )
record_hash   = SHA256( concat_over_nodes( line(node) ) )
```

Nodes are sorted by `identity_key` (ascending hex). The per-node `identity_key`/`content_hash` come
from `ledvar-core`; `labels`/`refs` canonicalisation reuses the protocol's SPEC §6.1 rules — UTF-8,
code-point ordering, minimal lowercase escaping, **no** Unicode normalization. The full byte-for-byte
spec and worked vectors are in [`HASHES.md`](HASHES.md).

## Use

```rust
use ledvar_core::Snapshot;
use ledvar_snapshot_hash::{record_hash, snapshot_hash};

// `snapshot` built or parsed via ledvar-core (it is validated first — SPEC §9).
let seal  = record_hash(&snapshot)?;   // the fingerprint seal + dedup key
let drift = snapshot_hash(&snapshot)?; // content-only — feeds the drift timeline
```

Both functions validate the snapshot before hashing and return an `Err` on ill-formed input; they never
hash something the protocol would reject.

## Conformance

An implementation of this convention (in any language) must:

1. be conformant to the **protocol** first (the vectors in the [`ledvar`](https://github.com/ledvar/ledvar)
   repo: golden hashes reproduced, every `reject-*` refused);
2. reproduce **every** vector in [`tests/golden.rs`](tests/golden.rs) — the worked example, the empty
   tree, the minimal node, and the astral-label canonical form;
3. refuse ill-formed snapshots with an error, never a hash.

## License

Apache-2.0. See [`LICENSE`](LICENSE) and [`NOTICE`](NOTICE).
