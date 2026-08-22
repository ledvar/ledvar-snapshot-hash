//! `ledvar-snapshot-hash` — the **ecosystem** set-level hash conventions over the frozen
//! Ledvar protocol. **Not part of the protocol** (DUVIDAS #1): another ecosystem on the same
//! protocol may not have these concepts at all and stays conformant.
//!
//! Two hashes, two questions (DUVIDAS #6):
//! - [`snapshot_hash`] covers only each node's `content` → *"did the machine change?"*
//!   (the drift timeline).
//! - [`record_hash`] covers the full fact — identity + content + labels + refs →
//!   *"did the record change?"* (the dedup key and the collector's seal, carried in the
//!   snapshot's `fingerprint` field — DUVIDAS #4).
//!
//! The normative recipe, with golden vectors, lives in `HASHES.md` at the crate root.
//! The per-node line is fixed-width — four 64-hex SHA-256 digests concatenated — so field
//! boundaries can never be confused by hostile values (safety by construction, not by
//! escaping discipline).

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use ledvar_core::{Error, Ref, Snapshot, canonical_json_string, validate};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

const HEX: &[u8; 16] = b"0123456789abcdef";

fn to_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0F) as usize] as char);
    }
    out
}

fn sha256_hex(input: &str) -> String {
    to_hex(&Sha256::digest(input.as_bytes()))
}

/// Canonical form of a node's `labels` (SPEC §6.1 rules): a JSON object, keys sorted by code
/// point (`BTreeMap` iteration order), minimal escaping with lowercase `\uXXXX`, no whitespace,
/// **no Unicode normalization**. Empty labels canonicalise to `{}`.
pub fn canonical_labels(labels: &BTreeMap<String, String>) -> String {
    let mut out = String::from("{");
    for (i, (key, value)) in labels.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&canonical_json_string(key));
        out.push(':');
        out.push_str(&canonical_json_string(value));
    }
    out.push('}');
    out
}

/// Canonical form of a node's `refs` (SPEC §6.1 rules): a JSON array of
/// `{"relation":…,"target":…}` objects, treated as a **set** — sorted by `(relation, target)`
/// and de-duplicated (a dependency declaration is a set, not a sequence). Empty refs
/// canonicalise to `[]`.
pub fn canonical_refs(refs: &[Ref]) -> String {
    let mut pairs: Vec<(&str, &str)> = refs
        .iter()
        .map(|r| (r.relation.as_str(), r.target.as_str()))
        .collect();
    pairs.sort_unstable();
    pairs.dedup();

    let mut out = String::from("[");
    for (i, (relation, target)) in pairs.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str("{\"relation\":");
        out.push_str(&canonical_json_string(relation));
        out.push_str(",\"target\":");
        out.push_str(&canonical_json_string(target));
        out.push('}');
    }
    out.push(']');
    out
}

/// Per-node lines, sorted by `identity_key`. Shared by both set hashes so they agree on
/// ordering; the caller picks which columns of each line to feed its hasher.
fn sorted_node_lines(snapshot: &Snapshot) -> Result<Vec<[String; 4]>, Error> {
    let mut lines = Vec::with_capacity(snapshot.tree.len());
    for node in &snapshot.tree {
        lines.push([
            node.identity_key()?,
            node.content_hash()?,
            sha256_hex(&canonical_labels(&node.labels)),
            sha256_hex(&canonical_refs(&node.refs)),
        ]);
    }
    lines.sort_unstable_by(|a, b| a[0].cmp(&b[0]));
    Ok(lines)
}

/// `snapshot_hash` — the identity of the **machine state**: SHA-256 over
/// `identity_key ‖ content_hash` of every node, nodes sorted by `identity_key` (DUVIDAS #1).
/// Labels and refs do NOT participate: a change to them is never drift.
///
/// Validates the snapshot first (SPEC §9: never hash ill-formed input).
pub fn snapshot_hash(snapshot: &Snapshot) -> Result<String, Error> {
    validate(snapshot)?;
    let mut h = Sha256::new();
    for line in sorted_node_lines(snapshot)? {
        h.update(line[0].as_bytes());
        h.update(line[1].as_bytes());
    }
    Ok(to_hex(&h.finalize()))
}

/// `record_hash` — the identity of the **full stored fact**: SHA-256 over the fixed-width
/// per-node line `identity_key ‖ content_hash ‖ SHA256(canonical_labels) ‖
/// SHA256(canonical_refs)` (4 × 64 hex), nodes sorted by `identity_key` (DUVIDAS #6). This is
/// the dedup key and the value a collector writes into the snapshot's `fingerprint` before
/// serialising (DUVIDAS #4). Snapshot metadata (timestamp etc.) never participates — otherwise
/// every collection would defeat write-on-change dedup.
///
/// Validates the snapshot first (SPEC §9: never hash ill-formed input).
pub fn record_hash(snapshot: &Snapshot) -> Result<String, Error> {
    validate(snapshot)?;
    let mut h = Sha256::new();
    for line in sorted_node_lines(snapshot)? {
        for field in &line {
            h.update(field.as_bytes());
        }
    }
    Ok(to_hex(&h.finalize()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_labels_and_refs_canonical_forms() {
        assert_eq!(canonical_labels(&BTreeMap::new()), "{}");
        assert_eq!(canonical_refs(&[]), "[]");
    }

    #[test]
    fn refs_are_a_set() {
        let a = Ref {
            relation: "b".into(),
            target: "t".into(),
        };
        let b = Ref {
            relation: "a".into(),
            target: "t".into(),
        };
        let unsorted_with_dup = [a.clone(), b.clone(), a.clone()];
        let sorted = [b, a];
        assert_eq!(canonical_refs(&unsorted_with_dup), canonical_refs(&sorted));
    }
}
