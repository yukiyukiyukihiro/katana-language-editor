use super::{DeclaredEffectKind, fixture_inputs, mapping_for, provenance};

fn plan_wire(
    mapping: &super::super::GenericInteractionMapping,
    evidence: &super::super::CanonicalLeafBindingEvidence,
    branches: &super::super::BranchCatalogArtifact,
    provenance: &super::ConsumerPlanProvenance,
) -> Result<serde_json::Value, String> {
    let plan = mapping.consumer_plan(evidence, branches, "macos-latest", provenance.clone())?;
    serde_json::to_value(plan).map_err(|error| error.to_string())
}

#[test]
fn preserves_distinct_run_provenance_for_same_mapping() -> Result<(), String> {
    let (evidence, branches) = fixture_inputs()?;
    let mut mapping = mapping_for(&evidence, &branches)?;
    for entry in &mut mapping.mappings {
        entry.declared_effect_kind = DeclaredEffectKind::KucRetainedUi;
    }

    let mut first_provenance = provenance();
    first_provenance.run_id = "first-run".into();
    first_provenance.source_closure_sha256 = format!("sha256:{}", "c".repeat(64));
    let mut second_provenance = provenance();
    second_provenance.run_id = "second-run".into();
    second_provenance.source_closure_sha256 = format!("sha256:{}", "d".repeat(64));

    let first_wire = plan_wire(&mapping, &evidence, &branches, &first_provenance)?;
    let second_wire = plan_wire(&mapping, &evidence, &branches, &second_provenance)?;

    assert_eq!(first_wire["stages"], second_wire["stages"]);
    assert_eq!(first_wire["run_id"], first_provenance.run_id);
    assert_eq!(
        first_wire["source_closure_sha256"],
        first_provenance.source_closure_sha256
    );
    assert_eq!(second_wire["run_id"], second_provenance.run_id);
    assert_eq!(
        second_wire["source_closure_sha256"],
        second_provenance.source_closure_sha256
    );
    Ok(())
}
