use super::test_support::{FixtureMutation, fixture, rejects};
use crate::source_closure::{
    branch_catalog::scope_evidence::BranchScopeEvidence, fingerprint::sha256_hex,
    root_model::CANONICAL_PROFILE_IDS,
};

#[test]
fn synthetic_authority_validates_nested_cfg_without_same_line_sibling_leakage() -> Result<(), String>
{
    let fixture = fixture()?;
    assert_eq!(
        fixture
            .source
            .profiles
            .iter()
            .map(|profile| profile.id.as_str())
            .collect::<Vec<_>>(),
        CANONICAL_PROFILE_IDS,
    );
    let nested = fixture.branch("outer::nested")?;
    let sibling = fixture.branch("outer::sibling")?;
    let ungated = fixture.branch("ungated")?;
    assert_eq!(nested.condition, sibling.condition);
    assert_eq!(nested.span.start_line, sibling.span.start_line);
    assert_eq!(nested.active_profile_ids, ["macos-latest"]);
    assert_eq!(
        sibling.active_profile_ids,
        ["macos-latest", "ubuntu-latest"]
    );
    assert_eq!(ungated.active_profile_ids, CANONICAL_PROFILE_IDS);
    let inactive = nested
        .inactive_profile_predicates
        .iter()
        .map(|predicate| (predicate.profile_id.as_str(), predicate.predicate.as_str()))
        .collect::<Vec<_>>();
    assert_eq!(
        inactive,
        [
            ("ubuntu-latest", "target_os=\"macos\""),
            ("windows-latest", "target_os=\"macos\""),
            ("windows-latest", "unix"),
        ]
    );
    assert!(ungated.inactive_profile_predicates.is_empty());
    fixture.validate()
}

#[test]
fn canonical_bytes_digest_and_all_three_roots_are_bound() -> Result<(), String> {
    let cases: [FixtureMutation; 7] = [
        ("embedded root", |f| {
            f.catalog.root.kle_tree_fingerprint.push_str("drift")
        }),
        ("branch root", |f| {
            f.branches.root.katana_tree_fingerprint.push_str("drift")
        }),
        ("canonical object", |f| {
            f.source.root.kuc_tree_fingerprint.push_str("drift")
        }),
        ("profile contents", |f| {
            f.source.profiles[1].inactive_cfg_edges.clear()
        }),
        ("bytes digest", |f| {
            f.catalog.source_closure_sha256.push_str("drift")
        }),
        ("exact bytes", |f| f.bytes.push(b' ')),
        ("invalid JSON", |f| f.bytes.push(b'x')),
    ];
    for (case, mutate) in cases {
        let mut changed = fixture()?;
        mutate(&mut changed);
        let result = changed.validate();
        assert!(result.is_err(), "accepted {case}");
    }
    let mut object_bytes_disagree = fixture()?;
    let mut other_source = object_bytes_disagree.source.clone();
    other_source.root.generator_fingerprint.push_str("drift");
    object_bytes_disagree.bytes = other_source.publication_bytes()?;
    object_bytes_disagree.catalog.source_closure_sha256 = sha256_hex(&object_bytes_disagree.bytes);
    rejects(&object_bytes_disagree, "source bytes/root mismatch")?;

    let mut revision = fixture()?;
    revision.source.root.katana_revision = "untrusted-revision".into();
    rejects(&revision, "schema/revision mismatch")
}

#[test]
fn authority_requires_exactly_the_three_canonical_profile_ids() -> Result<(), String> {
    let cases: [FixtureMutation; 4] = [
        ("missing", |f| {
            f.source.profiles.pop();
        }),
        ("extra", |f| {
            let mut profile = f.source.profiles[0].clone();
            profile.id = "other-runner".into();
            f.source.profiles.push(profile);
        }),
        ("duplicate", |f| {
            f.source.profiles.push(f.source.profiles[0].clone())
        }),
        ("replaced", |f| {
            f.source.profiles[0].id = "other-runner".into()
        }),
    ];
    for (case, mutate) in cases {
        let mut changed = fixture()?;
        mutate(&mut changed);
        changed.bytes = changed.source.publication_bytes()?;
        changed.catalog.source_closure_sha256 = sha256_hex(&changed.bytes);
        rejects(&changed, "exactly all three profiles")
            .map_err(|error| format!("{case}: {error}"))?;
    }
    Ok(())
}

#[test]
fn nested_edge_unknown_json_field_is_rejected() -> Result<(), String> {
    let fixture = fixture()?;
    let evidence = BranchScopeEvidence::Captured {
        catalog: Box::new(fixture.catalog.clone()),
    };
    let json = serde_json::to_vec(&evidence).map_err(|error| error.to_string())?;
    let restored: BranchScopeEvidence =
        serde_json::from_slice(&json).map_err(|error| error.to_string())?;
    restored.validate(&fixture.source, &fixture.bytes, &fixture.branches)?;

    let mut changed = serde_json::to_value(evidence).map_err(|error| error.to_string())?;
    changed["captured"]["catalog"]["branches"][0]["edge"]["unknown_scope_edge_field"] = true.into();
    let error = serde_json::from_value::<BranchScopeEvidence>(changed)
        .err()
        .ok_or("nested edge unknown field was silently accepted")?
        .to_string();
    assert!(error.contains("unknown_scope_edge_field"), "{error}");
    Ok(())
}
