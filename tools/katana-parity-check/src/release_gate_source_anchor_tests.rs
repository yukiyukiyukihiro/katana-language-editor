use crate::release_gate::ReleaseGateAudit;
#[path = "release_gate_source_anchor_support.rs"]
mod support;
use support::{
    assert_mutation_rejected, duplicate_validation_step, fixture, reorder_catalog_steps,
    replace_expected, unguarded_validation, validate_generation_workflow,
    validate_membership_review_upload,
};

#[test]
fn source_anchor_workflow_contract_accepts_current_workflow() -> Result<(), String> {
    validate_generation_workflow(&fixture())
}

#[test]
fn source_anchor_workflow_rejects_missing_and_reordered_steps() -> Result<(), String> {
    let original = fixture();
    assert_mutation_rejected(
        &original,
        replace_expected(
            &original,
            "      - name: Emit source anchor catalog",
            "      - name: Skip source anchor catalog",
            1,
        )?,
    )?;
    assert_reordered_catalog_steps_rejected(&original)
}

fn assert_reordered_catalog_steps_rejected(original: &str) -> Result<(), String> {
    assert_mutation_rejected(original, reorder_catalog_steps(original)?)
}

#[test]
fn source_anchor_workflow_rejects_authority_output_and_skip_mutations() -> Result<(), String> {
    let original = fixture();
    for mutated in [
        replace_expected(
            &original,
            "source-collection/source-closure.json",
            "other/source-closure.json",
            5,
        )?,
        replace_expected(
            &original,
            "source-anchor-catalog.json",
            "wrong-catalog.json",
            3,
        )?,
        replace_expected(
            &original,
            "          cargo run --locked -p katana-parity-check -- source-closure validate-source-anchors",
            "          echo skip && cargo run --locked -p katana-parity-check -- source-closure validate-source-anchors",
            1,
        )?,
        unguarded_validation(&original)?,
    ] {
        assert_mutation_rejected(&original, mutated)?;
    }
    Ok(())
}

#[test]
fn source_anchor_workflow_rejects_upload_target_mismatch() -> Result<(), String> {
    let original = fixture();
    assert_mutation_rejected(
        &original,
        replace_expected(
            &original,
            "path: katana-language-editor/target/source-closure/${{ env.SOURCE_CLOSURE_RUN_ID }}/source-anchor-catalog.json",
            "path: katana-language-editor/target/source-closure/other/source-anchor-catalog.json",
            1,
        )?,
    )
}

#[test]
fn source_anchor_workflow_rejects_extra_shell_and_duplicate_fields() -> Result<(), String> {
    let original = fixture();
    for mutated in [
        replace_expected(
            &original,
            "        run: >-\n          cargo run --locked -p katana-parity-check -- source-closure emit-source-anchors",
            "        env:\n          EXTRA: true\n        run: >-\n          cargo run --locked -p katana-parity-check -- source-closure emit-source-anchors",
            1,
        )?,
        replace_expected(
            &original,
            "          cargo run --locked -p katana-parity-check -- source-closure validate-source-anchors",
            "          echo skip\n          cargo run --locked -p katana-parity-check -- source-closure validate-source-anchors",
            1,
        )?,
        replace_expected(
            &original,
            "          path: katana-language-editor/target/source-closure/${{ env.SOURCE_CLOSURE_RUN_ID }}/source-anchor-catalog.json\n          if-no-files-found:",
            "          path: katana-language-editor/target/source-closure/${{ env.SOURCE_CLOSURE_RUN_ID }}/source-anchor-catalog.json\n          path: other/catalog.json\n          if-no-files-found:",
            1,
        )?,
        duplicate_validation_step(&original)?,
    ] {
        assert_mutation_rejected(&original, mutated)?;
    }
    Ok(())
}

#[test]
fn membership_review_upload_is_scoped_to_failed_source_collection() -> Result<(), String> {
    let workflow = fixture();
    validate_generation_workflow(&workflow)?;
    let lines = workflow.lines().collect::<Vec<_>>();
    let assemble = ReleaseGateAudit::job_section(&lines, "assemble-validate-materialize")?;
    let collection = ReleaseGateAudit::step_section(
        assemble,
        crate::release_gate_native_host_steps::COLLECTION_STEP,
    )?;
    let review = ReleaseGateAudit::step_section(assemble, "Inspect source membership candidates")?;
    let upload = ReleaseGateAudit::step_section(assemble, "Upload source membership review")?;
    ReleaseGateAudit::exact_trimmed_line(collection, "id: source_closure_materialization")?;
    assert!(
        !collection
            .iter()
            .any(|line| line.trim_start().starts_with("continue-on-error:"))
    );
    ReleaseGateAudit::exact_trimmed_line(
        review,
        "if: ${{ failure() && steps.source_closure_materialization.outcome == 'failure' }}",
    )?;
    ReleaseGateAudit::exact_trimmed_line(review, "id: source_membership_review")?;
    assert!(
        review
            .iter()
            .any(|line| line.contains("source-closure inspect-canonical-memberships"))
    );
    validate_membership_review_upload(upload)
}

#[test]
fn route_review_upload_is_scoped_to_failed_source_collection() -> Result<(), String> {
    let workflow = fixture();
    validate_generation_workflow(&workflow)?;
    let lines = workflow.lines().collect::<Vec<_>>();
    let assemble = ReleaseGateAudit::job_section(&lines, "assemble-validate-materialize")?;
    let review = ReleaseGateAudit::step_section(assemble, "Inspect source route candidates")?;
    let upload = ReleaseGateAudit::step_section(assemble, "Upload source route review")?;
    for required in [
        "if: ${{ failure() && steps.source_closure_materialization.outcome == 'failure' }}",
        "id: source_route_review",
        "cargo run --locked -p katana-parity-check -- source-closure inspect-source-candidates \\",
        "--input \"$review_root/assembled/source-closure-input.json\" \\",
        "--katana-repo ../katana > \"$review_root/source-route-review.json\"",
    ] {
        ReleaseGateAudit::exact_trimmed_line(review, required)?;
    }
    for required in [
        "if: ${{ failure() && steps.source_route_review.outcome == 'success' }}",
        "name: source-closure-route-review-${{ github.run_id }}-${{ github.run_attempt }}",
        "path: katana-language-editor/target/source-closure/${{ env.SOURCE_CLOSURE_RUN_ID }}/source-route-review.json",
        "if-no-files-found: error",
    ] {
        ReleaseGateAudit::exact_trimmed_line(upload, required)?;
    }
    Ok(())
}
