use crate::release_gate::ReleaseGateAudit;
use crate::release_gate_source_closure_test_graph::{
    WorkflowFixtureDocument, WorkflowGraphFixture,
};

use super::assert_error_contains;

const GENERATION_FOLDED_RUN_COUNT: usize = 7;
const CONSUMER_FOLDED_RUN_COUNT: usize = 4;
const GENERATION_STEP_JOB_COUNT: usize = 2;
const CONSUMER_STEP_JOB_COUNT: usize = 3;

pub(super) fn source_closure_native_host_contract_is_present() -> Result<(), String> {
    ReleaseGateAudit::validate_source_closure_native_host_contract()
}

pub(super) fn source_closure_native_host_contract_rejects_unsupported_collection_option()
-> Result<(), String> {
    let mut fixture = source_closure_graph_fixture()?;
    fixture.replace_expected(
        WorkflowFixtureDocument::Generation,
        "source-closure stage-source-closure\n",
        "source-closure stage-source-closure --artifact-dir artifacts\n",
        1,
    )?;
    let result = ReleaseGateAudit::validate_source_closure_workflow_graph(&fixture.graph());
    assert_error_contains(result, "--artifact-dir")
}

pub(super) fn source_closure_native_host_contract_rejects_early_publication() -> Result<(), String>
{
    let mut fixture = source_closure_graph_fixture()?;
    fixture.replace_expected(
        WorkflowFixtureDocument::Generation,
        "source-closure stage-source-closure\n",
        "source-closure materialize-closure\n",
        1,
    )?;
    let result = ReleaseGateAudit::validate_source_closure_workflow_graph(&fixture.graph());
    assert_error_contains(result, "stage-source-closure")
}

pub(super) fn source_closure_join_rejects_a_noncanonical_output_directory() -> Result<(), String> {
    use crate::release_gate_source_closure_artifact::CANONICAL_ARTIFACT_DIRECTORY;

    let output = format!("--output-dir {CANONICAL_ARTIFACT_DIRECTORY}");
    let mut fixture = source_closure_graph_fixture()?;
    fixture.replace_expected(
        WorkflowFixtureDocument::Consumer,
        &output,
        "--output-dir target/source-collection",
        1,
    )?;
    let result = ReleaseGateAudit::validate_source_closure_workflow_graph(&fixture.graph());
    assert_error_contains(result, &output)
}

pub(super) fn source_closure_materialize_recipe_rejects_unsupported_option() -> Result<(), String> {
    ReleaseGateAudit::validate_source_closure_materialize_recipe()?;
    let source = crate::release_gate_sources::JUSTFILE;
    let needle = "--canonical-root \"artifacts\"";
    if source.matches(needle).count() != 1 {
        return Err("materialize recipe mutation must target exactly one option".into());
    }
    let lines = source.replace(needle, "--artifact-dir \"artifacts\"");
    let lines = lines.lines().collect::<Vec<_>>();
    let result = ReleaseGateAudit::validate_source_closure_materialize_recipe_from_lines(&lines);
    assert_error_contains(result, "--canonical-root \"artifacts\"")
}

pub(super) fn source_closure_native_host_contract_rejects_push_execution() -> Result<(), String> {
    let mut fixture = source_closure_graph_fixture()?;
    fixture.replace_expected(
        WorkflowFixtureDocument::Consumer,
        "if: github.event_name == 'workflow_dispatch' && github.ref_protected && inputs.run_native_host_e2e == true",
        "if: github.event_name == 'push'",
        1,
    )?;
    let result = ReleaseGateAudit::validate_source_closure_workflow_graph(&fixture.graph());
    assert_error_contains(result, "workflow_dispatch")
}

pub(super) fn source_closure_native_host_contract_rejects_raw_control_env() -> Result<(), String> {
    let mut fixture = source_closure_graph_fixture()?;
    fixture.replace_expected(
        WorkflowFixtureDocument::Generation,
        "run: >-",
        "env:\n          KATANA_OPEN_WORKSPACE_PATH: /tmp/workspace\n        run: >-",
        GENERATION_FOLDED_RUN_COUNT,
    )?;
    fixture.replace_expected(
        WorkflowFixtureDocument::Consumer,
        "run: >-",
        "env:\n          KATANA_OPEN_WORKSPACE_PATH: /tmp/workspace\n        run: >-",
        CONSUMER_FOLDED_RUN_COUNT,
    )?;
    let result = ReleaseGateAudit::validate_source_closure_workflow_graph(&fixture.graph());
    assert_error_contains(result, "forbidden")
}

pub(super) fn source_closure_native_host_contract_rejects_fallback() -> Result<(), String> {
    let mut fixture = source_closure_graph_fixture()?;
    fixture.replace_expected(
        WorkflowFixtureDocument::Consumer,
        "--test physical_open_workspace -- --test-threads=1",
        "--test physical_open_workspace -- --test-threads=1 || true",
        1,
    )?;
    let result = ReleaseGateAudit::validate_source_closure_workflow_graph(&fixture.graph());
    assert_error_contains(result, "forbidden")
}

pub(super) fn source_closure_native_host_contract_rejects_missing_full_editor_parity_gate()
-> Result<(), String> {
    let mut fixture = source_closure_graph_fixture()?;
    fixture.replace_expected(
        WorkflowFixtureDocument::Consumer,
        "KATANA_REPO=../katana just full-parity-check",
        "true",
        1,
    )?;
    let result = ReleaseGateAudit::validate_source_closure_workflow_graph(&fixture.graph());
    assert_error_contains(result, "full KatanA editor parity gate")
}

pub(super) fn source_closure_native_host_contract_rejects_native_job_push_trigger()
-> Result<(), String> {
    let mut fixture = source_closure_graph_fixture()?;
    fixture.replace_expected(
        WorkflowFixtureDocument::Generation,
        "    steps:\n",
        "    push:\n      branches: [master]\n    steps:\n",
        GENERATION_STEP_JOB_COUNT,
    )?;
    fixture.replace_expected(
        WorkflowFixtureDocument::Consumer,
        "    steps:\n",
        "    push:\n      branches: [master]\n    steps:\n",
        CONSUMER_STEP_JOB_COUNT,
    )?;
    let result = ReleaseGateAudit::validate_source_closure_workflow_graph(&fixture.graph());
    assert_error_contains(result, "protected workflow_dispatch-only")
}

pub(super) fn source_closure_native_host_contract_rejects_native_job_environment_input()
-> Result<(), String> {
    let mut fixture = source_closure_graph_fixture()?;
    fixture.replace_expected(
        WorkflowFixtureDocument::Generation,
        "    steps:\n",
        "    env:\n      WORKSPACE_PATH: /tmp/workspace\n    steps:\n",
        GENERATION_STEP_JOB_COUNT,
    )?;
    fixture.replace_expected(
        WorkflowFixtureDocument::Consumer,
        "    steps:\n",
        "    env:\n      WORKSPACE_PATH: /tmp/workspace\n    steps:\n",
        CONSUMER_STEP_JOB_COUNT,
    )?;
    let result = ReleaseGateAudit::validate_source_closure_workflow_graph(&fixture.graph());
    assert_error_contains(result, "environment-variable inputs")
}

pub(super) fn source_closure_native_host_contract_rejects_duplicate_native_job()
-> Result<(), String> {
    let mut fixture = source_closure_graph_fixture()?;
    let caller = fixture.document(WorkflowFixtureDocument::Consumer);
    let duplicate = caller
        .find("  native-host-e2e:")
        .map(|index| caller[index..].to_string())
        .ok_or_else(|| "fixture native job missing".to_string())?;
    fixture.replace_expected(
        WorkflowFixtureDocument::Consumer,
        "  native-host-e2e:",
        &format!("  native-host-e2e:\n{duplicate}"),
        1,
    )?;
    let result = ReleaseGateAudit::validate_source_closure_workflow_graph(&fixture.graph());
    assert_error_contains(result, "exactly one native-host-e2e")
}

fn source_closure_graph_fixture() -> Result<WorkflowGraphFixture, String> {
    let fixture = WorkflowGraphFixture::active();
    fixture.assert_valid()?;
    Ok(fixture)
}
