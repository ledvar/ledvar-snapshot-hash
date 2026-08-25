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
        .insert("description".into(), "credenciais do backup".into());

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
        "c5509ddba92101faa17cf603b5df79ed4f26da4bd99d9e31ef7cc47b67c6b2d5"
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
    // Keys sort by code point ("controle" < "ﬀ" U+FB00 < "😀" U+1F600 — NOT UTF-16 order),
    // control chars escape as lowercase \uXXXX, astral/latin pass through verbatim, and no
    // Unicode normalization is applied.
    let mut labels = BTreeMap::new();
    labels.insert("controle".to_string(), "a\u{0001}b".to_string());
    labels.insert("ﬀ".to_string(), "latin".to_string());
    labels.insert("😀".to_string(), "astral".to_string());
    assert_eq!(
        canonical_labels(&labels),
        "{\"controle\":\"a\\u0001b\",\"ﬀ\":\"latin\",\"😀\":\"astral\"}"
    );
}

#[test]
fn label_or_ref_change_moves_record_but_not_snapshot() {
    let base = worked_example();
    // Label edited: description changes.
    let mut label_edit = base.clone();
    label_edit.tree[1]
        .labels
        .insert("description".into(), "credenciais do backup mysql".into());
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
