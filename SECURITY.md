# Security policy

## Reporting a vulnerability

**Do not open a public issue.**

Report privately through GitHub: **[Security → Report a vulnerability](https://github.com/ledvar/ledvar-snapshot-hash/security/advisories/new)**.
If that is unavailable to you, email **maykon.lma@gmail.com** — encrypted with the
[project signing key](https://ledvar.org/ledvar-public-key.asc) if you prefer
(fingerprint `750F 73CA 0EC5 9FB3 D945  CA12 911C CB7A 80D3 49FB`).

Please include the version, the snapshot that triggers it, and the hash you expected instead. A failing
test is the most useful thing you can send.

You will get an acknowledgement within **7 days**. There is no bounty; there is credit, if you want it.

## What counts as a vulnerability

This crate computes the hashes that the whole ecosystem trusts — the dedup key, the hash-chain, and the
`fingerprint` seal a gateway verifies. Treat as security issues:

- **A wrong hash.** Any snapshot that hashes differently here than [`HASHES.md`](HASHES.md) requires.
  This is the worst kind of bug in this codebase: the hash *is* the product. A silent divergence means
  two layers disagree about reality while both report success — a forged snapshot that passes, or a real
  change that is deduplicated away.
- **Ill-formed input that gets hashed instead of refused.** Validation runs before hashing, by design
  ([`SPEC.md` §9](https://github.com/ledvar/ledvar/blob/main/SPEC.md)). A snapshot that slips past it and
  produces a hash is a hole.
- **A hostile label/ref value that breaks the fixed-width line.** Labels and refs are digested to
  SHA-256 *before* entering the per-node concatenation, so a value full of separators or control
  characters cannot forge a field boundary. A path where it can is a vulnerability.
- **A panic, hang, or unbounded allocation on a hostile snapshot.** Hashing is meant to be safe to point
  at untrusted input; it must fail with an error, not die.
- **A dependency with a known advisory.** `cargo audit` runs on every change; tell us if you spot one it
  misses.

Ordinary bugs — a confusing message, a slow path — are not security issues. Open them publicly.

## Supported versions

Only the **latest** published version. Pre-1.0, a fix ships as a new MINOR or PATCH — there are no
backports to older lines. If the frozen recipe ever has to change, it is a coordinated migration
(new hashes, timelines re-baseline), announced — not a silent patch.

## The unsafe surface

`#![forbid(unsafe_code)]`. The crate depends only on `ledvar-core` and `sha2` — no C, no `unsafe`.
