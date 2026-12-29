//! Golden vectors of the ecosystem hash convention (HASHES.md). These constants FREEZE the
//! byte layout: any implementation, in any language, must reproduce every hash here exactly.
//! The per-node identity/content hashes come from the frozen protocol (ledvar-core); the
//! set-level layout is the ecosystem convention under test.

use ledvar_core::{Node, Ref, Snapshot};
use ledvar_snapshot_hash::{canonical_labels, record_hash, snapshot_hash};
use std::collections::{BTreeMap, BTreeSet};

fn snap(tree: Vec<Node>) -> Snapshot {
    Snapshot {
        protocol_version: "0.1.0".into(),
        origin_id: "srv-web-01".into(),
        provider_name: "files".into(),
        timestamp: 1_783_209_600,
        fingerprint: None,
        parent_origin_id: None,
        labels: BTreeMap::new(),
        tree,
    }
}

fn node(path: &[&str], content: &[(&str, &[&str])]) -> Node {
    Node {
        path: path.iter().map(|s| s.to_string()).collect(),
        content: content
            .iter()
            .map(|(k, vs)| {
                (
                    k.to_string(),
                    vs.iter().map(|s| s.to_string()).collect::<BTreeSet<_>>(),
                )
            })
            .collect(),
        labels: BTreeMap::new(),
        refs: Vec::new(),
    }
}

/// The worked example from HASHES.md: backup.sh (0744, one DECLARED ref) + secrets.cnf
/// (0600, one label). Tree is deliberately in non-sorted order to prove ordering by
/// identity_key (I(secrets) < I(backup)).
fn worked_example() -> Snapshot {
    let mut backup = node(
        &["files", "opt", "backup", "backup.sh"],
        &[("mode", &["0744"]), ("owner", &["root"]), ("type", &["file"])],
    );
    backup.refs.push(Ref {
        relation: "depends-on".into(),
        target: r#"["files","etc","mysql","secrets.cnf"]"#.into(),
    });

    let mut secrets = node(
        &["files", "etc", "mysql", "secrets.cnf"],
        &[("mode", &["0600"]), ("owner", &["root"]), ("type", &["file"])],
    );
    secrets
        .labels
        .insert("description".into(), "backup credentials".into());

    snap(vec![backup, secrets])
}

#[test]
fn worked_example_matches_golden_hashes() {
    let s = worked_example();
    assert_eq!(
        snapshot_hash(&s).unwrap(),
        "a522575a22ba6b65c7980d86421eff1993d5b9087c6697abdb7b13bf61cc2592"
    );
    assert_eq!(
        record_hash(&s).unwrap(),
        "4f880db4e55411292e557316ac78df5d774ba4517622da3f326eb9a1d2588ca6"
    );
}

#[test]
fn empty_tree_is_the_hash_of_the_empty_string() {
    let s = snap(vec![]);
    let empty = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    assert_eq!(snapshot_hash(&s).unwrap(), empty);
    assert_eq!(record_hash(&s).unwrap(), empty);
}

#[test]
fn minimal_node_matches_golden_hashes() {
    // path ["x"], content {"a":["v"]}, no labels/refs.
    let s = snap(vec![node(&["x"], &[("a", &["v"])])]);
    assert_eq!(
        snapshot_hash(&s).unwrap(),
        "1b91b0b8f742a13a750348d8bb40a46a03bf2eaac27aaf2c7745985d4a0b9184"
    );
    assert_eq!(
        record_hash(&s).unwrap(),
        "2a727594240875b30b704e981b56932fda26df5d0a790cdfa43c3a5911314c7d"
    );
}

#[test]
fn astral_labels_pin_code_point_order_and_escaping() {
    // Keys sort by code point ("control" < "ﬀ" U+FB00 < "😀" U+1F600 — NOT UTF-16 order),
    // control chars escape as lowercase \uXXXX, astral/latin pass through verbatim, and no
    // Unicode normalization is applied.
    let mut labels = BTreeMap::new();
    labels.insert("control".to_string(), "a\u{0001}b".to_string());
    labels.insert("ﬀ".to_string(), "latin".to_string());
    labels.insert("😀".to_string(), "astral".to_string());
    assert_eq!(
        canonical_labels(&labels),
        "{\"control\":\"a\\u0001b\",\"ﬀ\":\"latin\",\"😀\":\"astral\"}"
    );
}

#[test]
fn label_or_ref_change_moves_record_but_not_snapshot() {
    let base = worked_example();
    // Label edited: description changes.
    let mut label_edit = base.clone();
    label_edit.tree[1]
        .labels
        .insert("description".into(), "backup credentials for mysql".into());
    // Ref rewired: secrets.cnf -> pg_secrets.sh.
    let mut ref_edit = base.clone();
    ref_edit.tree[0].refs[0].target = r#"["files","opt","backup","pg_secrets.sh"]"#.into();

    for changed in [&label_edit, &ref_edit] {
        assert_eq!(
            snapshot_hash(changed).unwrap(),
            snapshot_hash(&base).unwrap(),
            "not drift"
        );
        assert_ne!(
            record_hash(changed).unwrap(),
            record_hash(&base).unwrap(),
            "but a new record"
        );
    }
}

#[test]
fn tree_order_is_irrelevant() {
    let a = worked_example();
    let mut b = worked_example();
    b.tree.reverse();
    assert_eq!(snapshot_hash(&a).unwrap(), snapshot_hash(&b).unwrap());
    assert_eq!(record_hash(&a).unwrap(), record_hash(&b).unwrap());
}

#[test]
fn refs_set_semantics_reach_the_record_hash() {
    let a = worked_example();
    let mut b = worked_example();
    let dup = b.tree[0].refs[0].clone();
    b.tree[0].refs.push(dup); // exact duplicate: canonicalises away
    assert_eq!(record_hash(&a).unwrap(), record_hash(&b).unwrap());
}

#[test]
fn ill_formed_snapshots_are_refused() {
    // SPEC §9: never hash ill-formed input — empty value set, and unsupported version.
    let mut bad_set = snap(vec![node(&["x"], &[])]);
    bad_set.tree[0].content.insert("a".into(), BTreeSet::new());
    assert!(snapshot_hash(&bad_set).is_err());
    assert!(record_hash(&bad_set).is_err());

    let mut bad_version = worked_example();
    bad_version.protocol_version = "9.0.0".into();
    assert!(record_hash(&bad_version).is_err());
}

/// Snapshot **metadata** must not reach either hash. This is the invariant the whole storage model
/// rests on: `record_hash` is the write-on-change dedup key, so if `timestamp` participated, every
/// collection cycle would produce a "new" record and the ledger would grow forever while nothing
/// actually changed — a failure that looks like normal operation, which is why it is pinned here.
///
/// `fingerprint` is excluded for a second reason: the collector stamps the record_hash *into* it, so a
/// hash that covered it could never be computed.
#[test]
fn snapshot_metadata_does_not_reach_either_hash() {
    let base = worked_example();
    let record = record_hash(&base).unwrap();
    let snapshot = snapshot_hash(&base).unwrap();

    // One helper, called once per field: change exactly that field and prove neither hash moved.
    let unchanged = |what: &str, mutate: &dyn Fn(&mut Snapshot)| {
        let mut v = worked_example();
        mutate(&mut v);
        assert_eq!(
            record_hash(&v).unwrap(),
            record,
            "changing {what} moved the record_hash — write-on-change dedup would break"
        );
        assert_eq!(
            snapshot_hash(&v).unwrap(),
            snapshot,
            "changing {what} moved the snapshot_hash — it would read as drift"
        );
    };

    unchanged("timestamp", &|s| s.timestamp = 1_999_999_999);
    unchanged("timestamp back to the epoch", &|s| s.timestamp = 0);
    unchanged("origin_id", &|s| s.origin_id = "another-host".into());
    unchanged("provider_name", &|s| s.provider_name = "sysctl".into());
    unchanged("parent_origin_id", &|s| {
        s.parent_origin_id = Some("cluster-a".into())
    });
    unchanged("fingerprint", &|s| s.fingerprint = Some("0".repeat(64)));
    unchanged("snapshot-level labels", &|s| {
        s.labels.insert("env".to_string(), "prod".to_string());
    });
}

/// The other half of the same contract: a change to what was actually *observed* must move both
/// hashes. Without this, the test above could be satisfied by a hash that ignores everything.
#[test]
fn a_content_change_moves_both_hashes() {
    let base = worked_example();
    let mut changed = worked_example();
    changed.tree[0]
        .content
        .insert("mode".to_string(), BTreeSet::from(["0777".to_string()]));

    assert_ne!(record_hash(&changed).unwrap(), record_hash(&base).unwrap());
    assert_ne!(snapshot_hash(&changed).unwrap(), snapshot_hash(&base).unwrap());
}

/// A node appearing or disappearing is drift, so it must move both hashes — the case a per-node-only
/// hash would miss if the set layout were ever weakened.
#[test]
fn adding_or_removing_a_node_moves_both_hashes() {
    let base = worked_example();
    let (r, s) = (record_hash(&base).unwrap(), snapshot_hash(&base).unwrap());

    let mut grown = worked_example();
    grown
        .tree
        .push(node(&["files", "etc", "new.conf"], &[("mode", &["0644"])]));
    assert_ne!(record_hash(&grown).unwrap(), r, "a new node is drift");
    assert_ne!(snapshot_hash(&grown).unwrap(), s, "a new node is drift");

    let mut shrunk = worked_example();
    shrunk.tree.pop();
    assert_ne!(record_hash(&shrunk).unwrap(), r, "a removed node is drift");
    assert_ne!(snapshot_hash(&shrunk).unwrap(), s, "a removed node is drift");
}

/// The two constants HASHES.md §6 declares frozen. The crate's own tests pinned the canonical *forms*
/// (`{}` and `[]`) but never their digests — and those digests are what an implementer in another
/// language compares against, since they are the values that appear in every node with no labels or no
/// refs. Pin them here so the table in the document cannot drift away from the code.
#[test]
fn the_frozen_empty_digests_match_the_document() {
    use sha2::{Digest, Sha256};
    let hex = |s: &str| {
        Sha256::digest(s.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    };
    assert_eq!(
        hex(&canonical_labels(&BTreeMap::new())),
        "44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a",
        "SHA256 of the empty-labels canonical form"
    );
    assert_eq!(
        hex(&ledvar_snapshot_hash::canonical_refs(&[])),
        "4f53cda18c2baa0c0354bb5f9a3ecbe5ed12ab4d8e11ba873c2f11161202b945",
        "SHA256 of the empty-refs canonical form"
    );
}

/// Pin every intermediate the worked vector publishes in HASHES.md §7, not just the two final hashes.
/// Those intermediates exist so an implementer whose output differs can localize the divergence — is
/// it the path, the content, the labels, the refs? — so a wrong one sends them chasing a ghost. The
/// final record_hash depends on all four, but only as a mixture: it cannot tell you *which* moved.
#[test]
fn the_worked_vectors_intermediates_match_the_document() {
    use sha2::{Digest, Sha256};
    let hex = |s: &str| {
        Sha256::digest(s.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    };
    let snap = worked_example();
    // tree[0] is backup.sh, tree[1] is secrets.cnf (the tree is deliberately unsorted).
    let (backup, secrets) = (&snap.tree[0], &snap.tree[1]);

    assert_eq!(
        backup.identity_key().unwrap(),
        "49f3844ff642157f02154bd812f06ae09404b259f0ba4c24d8bc21510360ef90",
        "I1"
    );
    assert_eq!(
        backup.content_hash().unwrap(),
        "25913c0936e870e25ac7a767eb991c58e18aa3a592624f90fe213e7c18bc22c5",
        "C1"
    );
    assert_eq!(
        hex(&canonical_labels(&backup.labels)),
        "44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a",
        "L1 (empty labels)"
    );
    assert_eq!(
        hex(&ledvar_snapshot_hash::canonical_refs(&backup.refs)),
        "61dbaeb188d381ddc0659aeb5fc32f53ef8b816b4a23d8172deb68327a0db88a",
        "R1"
    );

    assert_eq!(
        secrets.identity_key().unwrap(),
        "2a2ed9213d370d36db7daf2bcb57b030132534769da2071d335ee4dfb0e903b9",
        "I2"
    );
    assert_eq!(
        secrets.content_hash().unwrap(),
        "9c886631cc1c978cad6b0528c18e63be3298c4188f74afd329568c5c88ee77be",
        "C2"
    );
    assert_eq!(
        hex(&canonical_labels(&secrets.labels)),
        "6678e8ec8c574f3c81ddfc29a5727670b6fdf415a5fc81505c0ec3557a217d24",
        "L2"
    );
    assert_eq!(
        hex(&ledvar_snapshot_hash::canonical_refs(&secrets.refs)),
        "4f53cda18c2baa0c0354bb5f9a3ecbe5ed12ab4d8e11ba873c2f11161202b945",
        "R2 (empty refs)"
    );

    // And the ordering the document states: I2 < I1, so the concatenation is line2 ‖ line1.
    assert!(
        secrets.identity_key().unwrap() < backup.identity_key().unwrap(),
        "I2 must sort before I1"
    );
}

/// §2 says: **no Unicode normalization** — the string is hashed byte for byte as observed. The astral
/// vector already catches *compatibility* normalization (NFKC would turn the `ﬀ` ligature into `ff`),
/// but nothing caught *canonical* normalization, which is the one a foreign implementation is likely
/// to apply by accident: many stacks NFC-normalize strings on the way in or out of storage. An
/// implementation that did would agree with us on the ligature and still produce the wrong hash for
/// any accented text — the most ordinary content there is.
///
/// The two labels below are the same word to a reader and different bytes to the machine: precomposed
/// `é` (U+00E9) against `e` + combining acute (U+0301).
#[test]
fn canonical_normalization_is_never_applied() {
    let precomposed = with_label("caf\u{00e9}");
    let decomposed = with_label("cafe\u{0301}");

    assert_ne!(
        record_hash(&precomposed).unwrap(),
        record_hash(&decomposed).unwrap(),
        "NFC and NFD forms must hash differently — normalizing would silently change the fact"
    );
    // And the canonical form itself keeps the bytes it was given, rather than folding them.
    let mut nfd_labels = BTreeMap::new();
    nfd_labels.insert("k".to_string(), "cafe\u{0301}".to_string());
    assert!(
        canonical_labels(&nfd_labels).contains('\u{0301}'),
        "the combining mark must survive canonicalisation"
    );
}

/// §4 makes two claims about the fixed-width line that were asserted in prose and nowhere else.
///
/// The first is **diagnosis**: because every field occupies its own 64-char slice, comparing two lines
/// tells you *which* field moved without parsing anything. That only holds if a change is confined to
/// its own slice — which is what a digest-per-field buys and a raw concatenation would not.
///
/// The second is **robustness**: a value of any size or shape is digested before it is concatenated,
/// so it cannot enlarge a field or shift what follows it.
#[test]
fn each_field_stays_inside_its_own_slice_of_the_line() {
    use sha2::{Digest, Sha256};
    let hex = |s: &str| {
        Sha256::digest(s.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    };
    // The line as HASHES.md §4 defines it, rebuilt from the public parts.
    let line = |n: &Node| {
        [
            n.identity_key().unwrap(),
            n.content_hash().unwrap(),
            hex(&canonical_labels(&n.labels)),
            hex(&ledvar_snapshot_hash::canonical_refs(&n.refs)),
        ]
    };

    let base = node(&["a"], &[("k", &["v"])]);
    let mut labelled = base.clone();
    labelled
        .labels
        .insert("owner".to_string(), "platform".to_string());

    let (b, l) = (line(&base), line(&labelled));
    assert_eq!(b[0], l[0], "path did not change, so slice 1 must not");
    assert_eq!(b[1], l[1], "content did not change, so slice 2 must not");
    assert_ne!(b[2], l[2], "labels changed, so slice 3 must");
    assert_eq!(b[3], l[3], "refs did not change, so slice 4 must not");
    assert!(
        b.iter().chain(l.iter()).all(|f| f.len() == 64),
        "every slice is exactly 64 chars — that is what makes the comparison above possible"
    );

    // Robustness: hostile shapes and a 10 kB value still produce a line of exactly 256 chars, so
    // nothing can spill past its own field.
    for value in [
        "",
        &"f".repeat(64),
        &("a".repeat(64) + "\"}{[]," + &"b".repeat(64)),
        "\u{0000}\u{001f}\"\\",
        "😀",
        &"x".repeat(10_000),
    ] {
        let mut n = base.clone();
        n.labels.insert("k".to_string(), value.to_string());
        n.refs = vec![Ref {
            relation: "r".into(),
            target: value.into(),
        }];
        assert_eq!(
            line(&n).concat().len(),
            256,
            "the line must stay 4 x 64 for {value:?}"
        );
    }

    // The consequence: the same hostile string carried as a label and as a ref stays two different
    // facts — the fields cannot be confused for one another.
    let hostile = "a".repeat(64) + "\"}{[],";
    let mut labels = BTreeMap::new();
    labels.insert("k".to_string(), hostile.clone());
    assert_ne!(
        record_hash(&with_labels_and_refs(labels, Vec::new())).unwrap(),
        record_hash(&with_labels_and_refs(
            BTreeMap::new(),
            vec![Ref {
                relation: "k".into(),
                target: hostile
            }]
        ))
        .unwrap(),
        "the same value in a different field must remain a different fact"
    );
}

/// A one-node snapshot whose only label is `value` — the fixture the two vectors above share.
fn with_label(value: &str) -> Snapshot {
    let mut labels = BTreeMap::new();
    labels.insert("k".to_string(), value.to_string());
    with_labels_and_refs(labels, Vec::new())
}

/// A one-node snapshot carrying exactly the given `labels` and `refs`.
fn with_labels_and_refs(labels: BTreeMap<String, String>, refs: Vec<Ref>) -> Snapshot {
    let mut n = node(&["a"], &[("k", &["v"])]);
    n.labels = labels;
    n.refs = refs;
    snap(vec![n])
}

/// §2's escaping rule, at every point where two implementations silently disagree.
///
/// The rule is the protocol's own (`SPEC.md` §6.1), and every clause of it decides bytes that go
/// into a hash — so a reimplementation that reads it slightly differently produces a different
/// `record_hash` for perfectly ordinary text. What existed pinned only U+0001, whose escape is
/// `\u0001`: all digits. It could not tell `\u001a` from `\u001A`, and it never touched the five
/// controls that take a two-character form — a label holding a tab or a newline is not exotic.
#[test]
fn every_clause_of_the_escaping_rule_is_pinned() {
    let one = |k: &str, v: &str| {
        let mut m = BTreeMap::new();
        m.insert(k.to_string(), v.to_string());
        canonical_labels(&m)
    };

    // The five controls that have a two-character form take it — never \u0008 and friends.
    for (input, want) in [
        ("a\u{8}b", r#"{"k":"a\bb"}"#),
        ("a\u{9}b", r#"{"k":"a\tb"}"#),
        ("a\u{a}b", r#"{"k":"a\nb"}"#),
        ("a\u{c}b", r#"{"k":"a\fb"}"#),
        ("a\u{d}b", r#"{"k":"a\rb"}"#),
    ] {
        assert_eq!(one("k", input), want, "two-character form");
    }

    // Every other control takes \u00xx with LOWERCASE hex. U+001A is the case that matters: its
    // escape carries a hex letter, so it is the only shape that can fail if an encoder upper-cases.
    assert_eq!(
        one("k", "a\u{1a}b"),
        r#"{"k":"a\u001ab"}"#,
        "lowercase hex letter"
    );
    assert_eq!(
        one("k", "a\u{1f}b"),
        r#"{"k":"a\u001fb"}"#,
        "the top of the escaped range"
    );
    assert_eq!(
        one("k", "a\u{1}b"),
        r#"{"k":"a\u0001b"}"#,
        "the digits-only shape"
    );
    // And it applies to keys, not only to values.
    assert_eq!(
        one("k\u{1a}", "v"),
        r#"{"k\u001a":"v"}"#,
        "keys escape the same way"
    );

    // The only two non-controls escaped.
    assert_eq!(one("k", "a\"b\\c"), r#"{"k":"a\"b\\c"}"#);

    // The two an encoder most often escapes without being asked: neither is here.
    assert_eq!(one("k", "a/b"), r#"{"k":"a/b"}"#, "`/` is never escaped");
    // Written with an escape, not a literal byte, so the source file carries no control character.
    let del = "{\"k\":\"a\u{7f}b\"}";
    assert_eq!(one("k", "a\u{7f}b"), del, "U+007F is above the escaped range");

    // Verbatim, at the boundary just past the escaped range.
    assert_eq!(one("k", "a\u{20}b"), r#"{"k":"a b"}"#, "U+0020 is not a control");
    assert_eq!(one("k", "caf\u{e9}"), "{\"k\":\"caf\u{e9}\"}");
}
