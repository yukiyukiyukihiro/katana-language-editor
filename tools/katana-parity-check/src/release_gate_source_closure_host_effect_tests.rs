use crate::release_gate::ReleaseGateAudit;
use crate::release_gate_source_closure_test_graph::{
    WorkflowFixtureDocument, WorkflowGraphFixture,
};

#[test]
fn host_effect_rejects_missing_reviewed_source_output_bindings() -> Result<(), String> {
    for (needle, replacement) in [
        (
            "KLE_SOURCE_ARTIFACT_ID: ${{ needs.reviewed-source.outputs.artifact-id }}",
            "KLE_SOURCE_ARTIFACT_ID: stale",
        ),
        (
            "KLE_SOURCE_ARTIFACT_DIGEST: ${{ needs.reviewed-source.outputs.artifact-digest }}",
            "KLE_SOURCE_ARTIFACT_DIGEST: stale",
        ),
        (
            "KLE_SOURCE_RUN_ID: ${{ needs.reviewed-source.outputs.run-id }}",
            "KLE_SOURCE_RUN_ID: stale",
        ),
        (
            "KLE_SOURCE_ATTEMPT: ${{ needs.reviewed-source.outputs.attempt }}",
            "KLE_SOURCE_ATTEMPT: stale",
        ),
        (
            "KLE_SOURCE_CANDIDATE: ${{ needs.reviewed-source.outputs.candidate }}",
            "KLE_SOURCE_CANDIDATE: stale",
        ),
    ] {
        let mut fixture = fixture()?;
        fixture.replace_expected(WorkflowFixtureDocument::HostEffect, needle, replacement, 1)?;
        assert_host_effect_error(&fixture, needle)?;
    }
    Ok(())
}

#[test]
fn host_effect_rejects_missing_generator_output_contract() -> Result<(), String> {
    let mut fixture = fixture()?;
    fixture.replace_expected(
        WorkflowFixtureDocument::Generation,
        "artifact-digest: sha256:${{ steps.reviewed_upload.outputs.artifact-digest }}",
        "artifact-digest: ${{ steps.reviewed_upload.outputs.artifact-digest }}",
        1,
    )?;
    assert_host_effect_error(&fixture, "artifact-digest: sha256")
}

#[test]
fn host_effect_rejects_missing_reusable_generation_call() -> Result<(), String> {
    let mut fixture = fixture()?;
    fixture.replace_expected(
        WorkflowFixtureDocument::HostEffect,
        "uses: ./.github/workflows/source-closure-generation.yml",
        "uses: ./.github/workflows/other.yml",
        1,
    )?;
    assert_host_effect_error(&fixture, "source-closure-generation.yml")
}

#[test]
fn host_effect_rejects_mutable_checkout_and_attempt_identity() -> Result<(), String> {
    let mut checkout_fixture = fixture()?;
    checkout_fixture.replace_expected(
        WorkflowFixtureDocument::HostEffect,
        "ref: ${{ github.sha }}",
        "ref: master",
        1,
    )?;
    assert_host_effect_error(&checkout_fixture, "ref: ${{ github.sha }}")?;

    let mut attempt_fixture = fixture()?;
    attempt_fixture.replace_expected(
        WorkflowFixtureDocument::HostEffect,
        "KLE_SOURCE_ATTEMPT: ${{ needs.reviewed-source.outputs.attempt }}",
        "KLE_SOURCE_ATTEMPT: ${{ github.run_attempt }}",
        1,
    )?;
    assert_host_effect_error(&attempt_fixture, "KLE_SOURCE_ATTEMPT")
}

#[test]
fn host_effect_cannot_substitute_for_native_host_proof() -> Result<(), String> {
    let mut fixture = fixture()?;
    fixture.replace_expected(
        WorkflowFixtureDocument::HostEffect,
        "run: python scripts/testing/kle_host_workflow_producer.py capture",
        "run: python scripts/testing/kle_host_workflow_producer.py capture && just full-parity-check",
        1,
    )?;
    assert_host_effect_error(&fixture, "must not substitute for native host proof")
}

#[test]
fn host_effect_kuc_checkout_remains_registry_pinned() -> Result<(), String> {
    let mut fixture = fixture()?;
    fixture.replace_expected(
        WorkflowFixtureDocument::HostEffect,
        "      - name: Checkout KUC dependency source",
        "      - name: Checkout missing KUC dependency source",
        1,
    )?;
    match ReleaseGateAudit::validate_source_closure_workflow_graph(&fixture.graph()) {
        Err(error) if error.contains("host-effect job is missing") => Ok(()),
        Ok(()) => Err("expected Host Effect KUC checkout failure, got Ok".into()),
        Err(error) => Err(format!(
            "expected Host Effect KUC checkout failure, got {error}"
        )),
    }
}

fn fixture() -> Result<WorkflowGraphFixture, String> {
    let fixture = WorkflowGraphFixture::active();
    fixture.assert_valid()?;
    Ok(fixture)
}

fn assert_host_effect_error(fixture: &WorkflowGraphFixture, expected: &str) -> Result<(), String> {
    match ReleaseGateAudit::validate_source_closure_host_effect_contract(&fixture.graph()) {
        Err(error) if error.contains(expected) => Ok(()),
        Ok(()) => Err(format!("expected error containing {expected}, got Ok")),
        Err(error) => Err(format!("expected error containing {expected}, got {error}")),
    }
}
