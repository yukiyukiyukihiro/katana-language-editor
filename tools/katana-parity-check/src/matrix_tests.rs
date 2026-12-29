use super::*;
use crate::capability_manifest::CapabilityManifestAudit;

#[test]
fn matrix_enforces_26_unique_fail_closed_capabilities() -> Result<(), String> {
    assert_eq!(FEATURES.len(), REQUIRED_FEATURE_COUNT);
    CapabilityManifestAudit::validate_feature_set(FEATURES)?;
    for (index, feature) in FEATURES.iter().enumerate() {
        assert_feature_identity(feature, index);
        assert_source_evidence(feature);
        assert_kle_actual_input(feature);
    }
    Ok(())
}

fn assert_feature_identity(feature: &FeatureVerification, index: usize) {
    assert!(!feature.id.is_empty());
    assert!(FEATURES[..index].iter().all(|prior| prior.id != feature.id));
    assert!(
        feature.has_open_gap(),
        "missing explicit gap: {}",
        feature.id
    );
    assert_eq!(feature.manifest.katana_sources.len(), 1);
    assert!(feature.manifest.katana_sources[0].line > 0);
    assert!(!feature.manifest.katana_sources[0].marker.is_empty());
    assert_eq!(feature.manifest.owners, REQUIRED_OWNERS);
}

fn assert_source_evidence(feature: &FeatureVerification) {
    assert_eq!(feature.manifest.kle_actual_input.feature_id, feature.id);
    assert!(
        feature
            .manifest
            .kle_actual_input
            .selector
            .starts_with("public_show_")
    );
}

fn assert_kle_actual_input(feature: &FeatureVerification) {
    let input = &feature.manifest.kle_actual_input;
    let harness = &input.harness;
    assert_eq!(
        harness.public_show_callsite.source_path,
        KLE_ACTUAL_FRAME_HARNESS.public_show_callsite.source_path
    );
    assert!(harness.public_show_callsite.line > 0);
    assert_eq!(
        harness.scenario_implementation.source_path,
        KLE_ACTUAL_FRAME_HARNESS.scenario_implementation.source_path
    );
    assert!(harness.scenario_implementation.line > 0);
    assert_eq!(harness.symbol, "DirectTextSurfaceScenario");
    assert_eq!(harness.call_path, "DirectTextSurfaceScenario::run");
    assert!(harness.raw_input_root.line > 0);
    assert!(harness.raw_input_construction.line > 0);
}

#[test]
fn user_mandated_replace_remains_in_the_required_matrix() -> Result<(), String> {
    let replace = FEATURES
        .iter()
        .find(|feature| feature.id == "find-replace-ui")
        .ok_or_else(|| "find-replace-ui must exist in the required matrix".to_string())?;
    assert_eq!(
        replace.manifest.classification,
        EvidenceClassification::UserMandatedAdditional
    );
    assert!(replace.has_open_gap());
    Ok(())
}

#[test]
fn user_mandated_replace_leaf_is_separate_from_katana_find_navigation() -> Result<(), String> {
    let replace = FEATURES
        .iter()
        .find(|feature| feature.id == "find-replace-ui")
        .ok_or_else(|| "find-replace-ui must exist in the required matrix".to_string())?;
    let find = FEATURES
        .iter()
        .find(|feature| feature.id == "document-search")
        .ok_or_else(|| "document-search must exist in the required matrix".to_string())?;
    assert_ne!(replace.id, find.id);
    assert_ne!(
        replace.manifest.kle_actual_input.selector,
        find.manifest.kle_actual_input.selector
    );
    assert_ne!(
        replace.manifest.host_e2e.test.selector,
        find.manifest.host_e2e.test.selector
    );
    assert!(replace.has_open_gap());
    assert!(replace.remaining_gap.contains("replace"));
    Ok(())
}

#[test]
fn historical_matrix_shape_symbols_remain_test_reachable() {
    let feature = &FEATURES[0];
    assert!(!feature.name.is_empty());
    assert!(!feature.automated_checks.is_empty());
    assert!(!feature.is_storybook_only());
    assert_eq!(
        TEST_MANIFEST.classification,
        EvidenceClassification::ConfirmedKatana
    );
}
