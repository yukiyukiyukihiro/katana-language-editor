#[test]
fn inventory_has_the_exact_required_leaf_set() {
    validate_inventory_shape(LEAVES).unwrap();
}

#[test]
fn rejects_duplicate_leaf() {
    let mut leaves = LEAVES.to_vec();
    leaves[1].id = leaves[0].id;
    assert!(
        validate_inventory(&leaves)
            .unwrap_err()
            .contains("duplicate")
    );
}

#[test]
fn rejects_non_actual_leaf_evidence() {
    let mut leaves = LEAVES.to_vec();
    leaves[0].kle.kind = LeafEvidenceKind::StorybookOnly;
    assert!(
        validate_inventory(&leaves)
            .unwrap_err()
            .contains("non-actual KLE evidence")
    );
}

#[test]
fn rejects_every_non_actual_leaf_evidence_kind() {
    for kind in REJECTED_KLE_EVIDENCE_KINDS {
        let mut leaves = LEAVES.to_vec();
        leaves[0].kle.kind = *kind;
        assert!(
            validate_inventory(&leaves)
                .unwrap_err()
                .contains("non-actual KLE evidence")
        );
    }
}

#[test]
fn rejects_missing_leaf_count() {
    assert!(
        validate_inventory(&LEAVES[..REQUIRED_LEAF_COUNT - 1])
            .unwrap_err()
            .contains("expected")
    );
}

#[test]
fn rejects_unexpected_leaf_id_even_when_count_is_preserved() {
    let mut leaves = LEAVES.to_vec();
    leaves[0].id = "toolbar.unexpected";
    assert!(
        validate_inventory(&leaves)
            .unwrap_err()
            .contains("IDs do not match")
    );
}

#[test]
fn accepts_a_leaf_with_actual_raw_input_show_and_exact_case_assertions() {
    let fixture = Fixture::new();
    validate_leaf(&FIXTURE_LEAF, &fixture.katana_root, &fixture.kle_root).unwrap();
}
