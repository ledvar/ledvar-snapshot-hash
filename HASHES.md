# The Ledvar ecosystem hash convention

- **Status:** FROZEN (v1). Any change to this recipe changes hashes — which breaks dedup and existing
  chains; only with a coordinated migration.
- **Scope:** this is an **ECOSYSTEM** convention, not part of the Ledvar protocol. The protocol (repo
  `ledvar`, frozen SPEC) defines only the **per-node** hashes; another implementation of the protocol
  may have none of this and still conform.
- **Reference implementation:** the `ledvar-snapshot-hash` crate in this repository. The golden vectors
  live in `tests/golden.rs` — **any** implementation, in any language, must reproduce them byte for
  byte.

---

## 1. The two hashes, the two questions

| Hash | Covers | Answers | Used for |
|---|---|---|---|
| `snapshot_hash` | each node's `content` only | "did the **machine** change?" | the DRIFT timeline |
| `record_hash` | the complete fact (identity + content + labels + refs) | "did the **record** change?" | the DEDUP key; the seal the collector writes into the snapshot's `fingerprint` |

Snapshot metadata (`timestamp`, `origin_id`, `provider_name`, `fingerprint`, `parent_origin_id`, the
snapshot's own `labels`) participates in **neither** — otherwise every collection would become a new
row and write-on-change would die.

## 2. Serialization rules (identical to the protocol's [`SPEC.md`](https://github.com/ledvar/ledvar) §6.1)

Every canonical form below uses **the same rules** as the protocol's canonical form:

- **UTF-8** bytes;
- ordering by **code point** (= UTF-8 byte order; **not** UTF-16);
- **minimal** RFC 8259 escaping: only `"`, `\` and the controls U+0000..U+001F are escaped — the five
  with a two-character form take it (`\b` `\t` `\n` `\f` `\r`), and every other control takes
  `\u00xx` with **lowercase** hex digits (`\u001f`, never `\u001F`). Everything else — accents,
  astral planes, PUA, `/`, and U+007F (DEL) — passes through **verbatim**;
- **NO Unicode normalization** (no NFC/NFD/NFKC/NFKD) — the string goes in byte for byte as observed;
- no whitespace.

## 3. Canonical forms of the non-protocol fields

**`canonical(labels)`** — a JSON object, keys ordered by code point:

```
{}                                              (empty labels)
{"description":"backup credentials"}
{"control":"a\u0001b","ﬀ":"latin","😀":"astral"}   (order: control < U+FB00 < U+1F600)
```

**`canonical(refs)`** — a JSON array of `{"relation":…,"target":…}` objects (keys in that order),
treated as a **SET**: ordered by `(relation, target)` and **de-duplicated** (a dependency declaration
is a set, not a sequence):

```
[]                                              (empty refs)
[{"relation":"depends-on","target":"[\"files\",\"etc\",\"mysql\",\"secrets.cnf\"]"}]
```

(A `target` names the node it points at by that node's `path`, written as a canonical JSON list — the
same form §2 defines, so a ref is compared and hashed by the identity of what it points to, never by a
free-form string.)

## 4. The per-node line — fixed width, 4 × 64 hex

```
line(node) = identity_key ‖ content_hash ‖ SHA256(canonical(labels)) ‖ SHA256(canonical(refs))
```

- `identity_key` and `content_hash` come **from the protocol** (ledvar-core): lowercase-hex SHA-256 of
  the canonical forms of `path` and `content`.
- All four fields are SHA-256 in lowercase hex = **exactly 64 chars each** → the line is 256 chars and
  **there are no boundaries to confuse** (safety by construction: a hostile value in a label or ref is
  digested BEFORE it enters the concatenation; the outer layer only ever sees `[0-9a-f]`).
- Diagnosis for free: comparing the fixed slices of two lines tells you WHICH field changed
  (path/content/labels/refs) without parsing anything.

## 5. The set-level hashes

Nodes ordered by `identity_key` **ascending** (byte order of the hex, which in lowercase hex is string
order). The hex chars are concatenated as UTF-8 bytes, with no separators. SHA-256, lowercase hex.

```
snapshot_hash = SHA256( concat_per_node( identity_key ‖ content_hash ) )
record_hash   = SHA256( concat_per_node( line(node) ) )
```

**Precondition (SPEC §9):** the snapshot must be well-formed — validate it with the protocol library
first; ill-formed input is an ERROR, never a hash.

## 6. Edge cases (frozen)

| Case | Value |
|---|---|
| empty `tree` (both hashes) | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `SHA256("{}")` (empty labels) | `44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a` |
| `SHA256("[]")` (empty refs) | `4f53cda18c2baa0c0354bb5f9a3ecbe5ed12ab4d8e11ba873c2f11161202b945` |

## 7. Worked vector (golden)

A snapshot with 2 nodes, `tree` deliberately out of order:

```json
{ "protocol_version": "0.1.0", "origin_id": "srv-web-01", "provider_name": "files",
  "timestamp": 1783209600,
  "tree": [
    { "path": ["files","opt","backup","backup.sh"],
      "content": { "mode": ["0744"], "owner": ["root"], "type": ["file"] },
      "refs": [ { "relation": "depends-on",
                  "target": "[\"files\",\"etc\",\"mysql\",\"secrets.cnf\"]" } ] },
    { "path": ["files","etc","mysql","secrets.cnf"],
      "content": { "mode": ["0600"], "owner": ["root"], "type": ["file"] },
      "labels": { "description": "backup credentials" } }
  ] }
```

Intermediates:

```
backup.sh   : I₁ = 49f3844ff642157f02154bd812f06ae09404b259f0ba4c24d8bc21510360ef90
              C₁ = 25913c0936e870e25ac7a767eb991c58e18aa3a592624f90fe213e7c18bc22c5
              L₁ = 44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a   (labels {})
              R₁ = 61dbaeb188d381ddc0659aeb5fc32f53ef8b816b4a23d8172deb68327a0db88a
secrets.cnf : I₂ = 2a2ed9213d370d36db7daf2bcb57b030132534769da2071d335ee4dfb0e903b9
              C₂ = 9c886631cc1c978cad6b0528c18e63be3298c4188f74afd329568c5c88ee77be
              L₂ = 6678e8ec8c574f3c81ddfc29a5727670b6fdf415a5fc81505c0ec3557a217d24
              R₂ = 4f53cda18c2baa0c0354bb5f9a3ecbe5ed12ab4d8e11ba873c2f11161202b945   (refs [])

ordering: I₂ < I₁  →  concat(line₂, line₁)

snapshot_hash = a522575a22ba6b65c7980d86421eff1993d5b9087c6697abdb7b13bf61cc2592
record_hash   = 4f880db4e55411292e557316ac78df5d774ba4517622da3f326eb9a1d2588ca6
```

The property this vector demonstrates: editing only the `description` label (or re-pointing the ref)
changes the `record_hash` (a new row in the history) and does **not** change the `snapshot_hash` (it is
not drift).

## 8. Conformance

An implementation of this convention (in any language) MUST:

1. conform to the **protocol** first (vectors from the `ledvar` repo: golden hashes reproduced, and
   every `reject-*` refused);
2. reproduce **all** the vectors in this repo's `tests/golden.rs` — including the worked vector, the
   empty tree, the minimal node, the astral canonical form of labels, and the metadata-independence
   vector (varying `timestamp`, `origin_id`, `provider_name`, `parent_origin_id`, `fingerprint` and the
   snapshot's `labels` must move neither hash);
3. refuse (an error, never a hash) ill-formed snapshots.

## 9. Longevity

- SHA-256 throughout, consistent with the protocol (which fixes SHA-256 for the per-node hashes — the
  security ceiling is its; using a larger digest only here would raise nothing).
- The §2 rules are independent of the Unicode version (code points are frozen by the consortium's
  formal guarantee; no table-sensitive operation — normalization, collation, case folding —
  participates).
- The protocol is STABLE at 0.1.x (DRAFT/beta), NOT "frozen": a MINOR within 0.x may move the canonical
  form (SPEC §10) — and then the ecosystem hashes move with it. Within one MINOR they are fixed.
- If the protocol changes its hash (a MINOR within 0.x, or a MAJOR later), this convention migrates
  with it — a different hash universe, timelines restarting from a baseline, exactly as SPEC §10
  already anticipates.
