use crate::release_gate::ReleaseGateAudit;
use crate::release_gate_source_closure_test_graph::{
    WorkflowFixtureDocument, WorkflowGraphFixture,
};

const CONSUMER_KUC_CHECKOUT_MUTATION_COUNT: usize = 3;

fn assert_error_contains(result: Result<(), String>, expected: &str) -> Result<(), String> {
    match result {
        Ok(()) => Err(format!("expected error containing {expected}, got Ok")),
        Err(error) if error.contains(expected) => Ok(()),
        Err(error) => Err(format!("expected error containing {expected}, got {error}")),
    }
}

#[test]
fn source_closure_contract_rejects_missing_kuc_dependency_checkout() -> Result<(), String> {
    let mut fixture = workflow_fixture()?;
    replace_existing_kuc_checkouts(
        &mut fixture,
        "      - name: Checkout KUC dependency source",
        "      - name: Checkout missing KUC dependency source",
    )?;
    assert_error_contains(validate(&fixture), "Checkout KUC dependency source")
}

#[test]
fn source_closure_contract_rejects_kuc_checkout_missing_only_from_native_host_job()
-> Result<(), String> {
    let mut fixture = workflow_fixture()?;
    fixture.replace_last_expected(
        WorkflowFixtureDocument::Consumer,
        "      - name: Checkout KUC dependency source",
        "      - name: Checkout missing KUC dependency source",
        3,
    )?;
    assert_error_contains(validate(&fixture), "native-host-e2e job is missing")
}

#[test]
fn source_closure_contract_rejects_unpinned_kuc_dependency_checkout() -> Result<(), String> {
    let expected = expected_kuc_ref()?;
    let mut fixture = workflow_fixture()?;
    replace_existing_kuc_checkouts(&mut fixture, &expected, "ref: master")?;
    assert_error_contains(validate(&fixture), &expected)
}

#[test]
fn source_closure_contract_rejects_mutable_kle_checkout_ref() -> Result<(), String> {
    let mut fixture = workflow_fixture()?;
    fixture.replace_expected(
        WorkflowFixtureDocument::Generation,
        "ref: ${{ github.sha }}",
        "ref: master",
        2,
    )?;
    fixture.replace_expected(
        WorkflowFixtureDocument::Consumer,
        "ref: ${{ github.sha }}",
        "ref: master",
        3,
    )?;
    assert_error_contains(validate(&fixture), "immutable triggering commit")
}

#[test]
fn source_closure_contract_rejects_line_ending_conversion() -> Result<(), String> {
    let mut fixture = workflow_fixture()?;
    fixture.replace_expected(
        WorkflowFixtureDocument::Generation,
        "      - name: Disable Git line-ending conversion",
        "      - name: Allow Git line-ending conversion",
        1,
    )?;
    fixture.replace_expected(
        WorkflowFixtureDocument::Consumer,
        "      - name: Disable Git line-ending conversion",
        "      - name: Allow Git line-ending conversion",
        1,
    )?;
    assert_error_contains(validate(&fixture), "Disable Git line-ending conversion")
}

#[test]
fn source_closure_contract_rejects_missing_fixed_katana_dependency_fetch() -> Result<(), String> {
    let mut fixture = workflow_fixture()?;
    fixture.replace_expected(
        WorkflowFixtureDocument::Generation,
        "      - name: Fetch fixed KatanA dependencies",
        "      - name: Fetch missing KatanA dependencies",
        1,
    )?;
    assert_error_contains(validate(&fixture), "Fetch fixed KatanA dependencies")
}

#[test]
fn source_closure_contract_rejects_missing_kle_release_parity_validation() -> Result<(), String> {
    let mut fixture = workflow_fixture()?;
    fixture.replace_expected(
        WorkflowFixtureDocument::Consumer,
        "      - name: Validate KLE release parity",
        "      - name: Skip KLE release parity",
        1,
    )?;
    assert_error_contains(validate(&fixture), "Validate KLE release parity")
}

#[test]
fn source_closure_contract_rejects_missing_generic_interaction_annotation_catalog()
-> Result<(), String> {
    let mut fixture = workflow_fixture()?;
    fixture.replace_expected(
        WorkflowFixtureDocument::Generation,
        "      - name: Emit generic interaction annotation catalog",
        "      - name: Skip generic interaction annotation catalog",
        1,
    )?;
    assert_error_contains(
        validate(&fixture),
        "Emit generic interaction annotation catalog",
    )
}

#[test]
fn source_closure_contract_rejects_default_artifact_directory() -> Result<(), String> {
    let mut fixture = workflow_fixture()?;
    fixture.replace_expected(
        WorkflowFixtureDocument::Consumer,
        "artifacts/v0-1-0/source-closure-input/4f6a6287c650a38633c7baeb544a92e739c68567/artifacts",
        "target/katana-parity-check/artifacts",
        3,
    )?;
    assert_error_contains(validate(&fixture), "canonical artifact directory")
}

#[test]
fn source_closure_contract_rejects_single_text_edit_seed() -> Result<(), String> {
    let mut fixture = workflow_fixture()?;
    fixture.replace_expected(
        WorkflowFixtureDocument::Generation,
        "--seed-manifest docs/v0-1-0-source-closure-roots.json",
        "--seed-path crates/katana-ui/src/views/panels/editor/text_edit.rs",
        1,
    )?;
    assert_error_contains(
        validate(&fixture),
        "--seed-manifest docs/v0-1-0-source-closure-roots.json",
    )
}

#[test]
fn source_closure_recipe_rejects_the_legacy_single_seed() -> Result<(), String> {
    ReleaseGateAudit::validate_source_closure_input_recipes()?;
    let source = crate::release_gate_sources::JUSTFILE;
    let needle = "--seed-manifest \"{{REPO_ROOT}}/docs/v0-1-0-source-closure-roots.json\"";
    if source.matches(needle).count() != 1 {
        return Err("Justfile seed mutation must target exactly one recipe argument".into());
    }
    let lines = source.replace(
        needle,
        "--seed-path \"crates/katana-ui/src/views/panels/editor/text_edit.rs\"",
    );
    let lines = lines.lines().collect::<Vec<_>>();
    assert_error_contains(
        ReleaseGateAudit::validate_source_closure_input_recipes_from_lines(&lines),
        "--seed-manifest",
    )
}

#[test]
fn source_closure_contract_rejects_missing_requirement_source_aliases() -> Result<(), String> {
    let mut fixture = workflow_fixture()?;
    fixture.replace_expected(
        WorkflowFixtureDocument::Generation,
        "          --requirement-source-aliases docs/v0-1-0-editor-requirement-source-aliases.json\n",
        "",
        1,
    )?;
    assert_error_contains(validate(&fixture), "--requirement-source-aliases")
}

fn workflow_fixture() -> Result<WorkflowGraphFixture, String> {
    let fixture = WorkflowGraphFixture::active();
    fixture.assert_valid()?;
    Ok(fixture)
}

fn validate(fixture: &WorkflowGraphFixture) -> Result<(), String> {
    ReleaseGateAudit::validate_source_closure_workflow_graph(&fixture.graph())
}

fn replace_existing_kuc_checkouts(
    fixture: &mut WorkflowGraphFixture,
    needle: &str,
    replacement: &str,
) -> Result<(), String> {
    fixture.replace_expected(WorkflowFixtureDocument::Generation, needle, replacement, 2)?;
    fixture.replace_expected(
        WorkflowFixtureDocument::Consumer,
        needle,
        replacement,
        CONSUMER_KUC_CHECKOUT_MUTATION_COUNT,
    )
}

fn expected_kuc_ref() -> Result<String, String> {
    let manifest: toml::Value = toml::from_str(crate::release_gate_sources::WORKSPACE_MANIFEST)
        .map_err(|error| error.to_string())?;
    let version = manifest
        .get("workspace")
        .and_then(|value| value.get("dependencies"))
        .and_then(|value| value.get("katana-ui-core"))
        .and_then(|value| value.get("version"))
        .and_then(toml::Value::as_str)
        .ok_or("fixture requires a KUC version")?;
    let exact_version = version
        .strip_prefix('=')
        .ok_or("KUC must be exact-pinned")?;
    Ok(format!("ref: v{exact_version}"))
}
