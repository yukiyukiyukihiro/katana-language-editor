use crate::release_gate::ReleaseGateAudit;
use crate::release_gate_source_closure_test_graph::{
    WorkflowFixtureDocument, WorkflowGraphFixture,
};

#[test]
fn native_host_contract_rejects_missing_same_run_layout_artifact() -> Result<(), String> {
    let mut fixture = fixture()?;
    replace_layout_artifact(&mut fixture, "source-closure-native-host-e2e-stale-run")?;
    assert_error(fixture, "native host layout")
}

#[test]
fn native_host_contract_rejects_layout_artifact_without_attempt() -> Result<(), String> {
    let mut fixture = fixture()?;
    replace_layout_artifact(
        &mut fixture,
        "source-closure-native-host-e2e-${{ github.run_id }}",
    )?;
    assert_error(fixture, "native host layout")
}

#[test]
fn native_host_contract_rejects_missing_mapping_input() -> Result<(), String> {
    let mut fixture = fixture()?;
    fixture.replace_expected(
        WorkflowFixtureDocument::Generation,
        "      - name: Upload source mapping input",
        "      - name: Skip source mapping input",
        1,
    )?;
    assert_error(fixture, "Upload source mapping input")
}

#[test]
fn native_host_contract_rejects_missing_action_origins_mapping_input() -> Result<(), String> {
    let mut fixture = fixture()?;
    fixture.replace_expected(
        WorkflowFixtureDocument::Generation,
        "            katana-language-editor/target/source-closure/${{ env.SOURCE_CLOSURE_RUN_ID }}/source-collection/action-origins.json\n",
        "",
        1,
    )?;
    assert_error(fixture, "action-origins.json")
}

#[test]
fn native_host_contract_rejects_missing_mapping_input_runtime_guard() -> Result<(), String> {
    let mut fixture = fixture()?;
    fixture.replace_expected(
        WorkflowFixtureDocument::Generation,
        "            if [[ ! -f \"$required\" || -L \"$required\" || ! -s \"$required\" ]]; then\n",
        "",
        1,
    )?;
    assert_error(fixture, "if [[ ! -f \"$required\"")
}

#[test]
fn source_closure_reruns_keep_capture_identity_and_replace_artifacts() -> Result<(), String> {
    let fixture = fixture()?;
    assert_capture_identity(&fixture)?;
    assert_rerun_replaces_artifacts(&fixture)
}

fn assert_capture_identity(fixture: &WorkflowGraphFixture) -> Result<(), String> {
    assert!(
        fixture
            .document(WorkflowFixtureDocument::Generation)
            .contains("SOURCE_CLOSURE_RUN_ID: ${{ github.run_id }}")
    );
    assert!(
        !fixture
            .document(WorkflowFixtureDocument::Generation)
            .contains("SOURCE_CLOSURE_RUN_ID: ${{ github.run_id }}-${{ github.run_attempt }}")
    );
    assert!(
        !fixture
            .document(WorkflowFixtureDocument::Consumer)
            .contains("SOURCE_CLOSURE_RUN_ID: ${{ github.run_id }}-${{ github.run_attempt }}")
    );
    Ok(())
}

fn assert_rerun_replaces_artifacts(fixture: &WorkflowGraphFixture) -> Result<(), String> {
    for (document, artifact) in [
        (
            WorkflowFixtureDocument::Generation,
            "source-closure-generic-interaction-annotations-${{ github.run_id }}",
        ),
        (
            WorkflowFixtureDocument::Generation,
            "source-closure-mapping-input-${{ github.run_id }}",
        ),
        (
            WorkflowFixtureDocument::Consumer,
            "source-closure-assembled-${{ github.run_id }}-${{ github.run_attempt }}",
        ),
        (
            WorkflowFixtureDocument::Generation,
            "source-closure-native-host-e2e-${{ github.run_id }}-${{ github.run_attempt }}",
        ),
    ] {
        assert_upload_is_replaced(fixture.document(document), artifact)?;
    }
    Ok(())
}

fn fixture() -> Result<WorkflowGraphFixture, String> {
    let fixture = WorkflowGraphFixture::active();
    fixture.assert_valid()?;
    Ok(fixture)
}

fn replace_layout_artifact(
    fixture: &mut WorkflowGraphFixture,
    replacement: &str,
) -> Result<(), String> {
    let needle = "source-closure-native-host-e2e-${{ github.run_id }}-${{ github.run_attempt }}";
    fixture.replace_expected(WorkflowFixtureDocument::Generation, needle, replacement, 1)?;
    fixture.replace_expected(WorkflowFixtureDocument::Consumer, needle, replacement, 1)
}

fn assert_error(fixture: WorkflowGraphFixture, expected: &str) -> Result<(), String> {
    match ReleaseGateAudit::validate_source_closure_workflow_graph(&fixture.graph()) {
        Err(error) if error.contains(expected) => Ok(()),
        Ok(()) => Err(format!("expected error containing {expected}, got Ok")),
        Err(error) => Err(format!("expected error containing {expected}, got {error}")),
    }
}

fn assert_upload_is_replaced(workflow: &str, artifact_name: &str) -> Result<(), String> {
    let start = workflow
        .find(artifact_name)
        .ok_or_else(|| format!("missing source-closure upload artifact {artifact_name}"))?;
    let step = workflow[start..]
        .split("      - name:")
        .next()
        .ok_or_else(|| format!("missing source-closure upload step for {artifact_name}"))?;
    if step.contains("overwrite: true") {
        Ok(())
    } else {
        Err(format!(
            "source-closure upload artifact must overwrite on rerun: {artifact_name}"
        ))
    }
}
