use crate::release_gate::ReleaseGateAudit;
use crate::release_gate_source_closure_graph::SourceClosureWorkflowGraph;
use crate::release_gate_sources::{KLE_HOST_EFFECT_WORKFLOW, SOURCE_CLOSURE_CONSUMER_WORKFLOW};

const SOURCE_ANCHOR_CATALOG_STEP_CHUNK_COUNT: usize = 3;

fn fixture() -> String {
    crate::release_gate_sources::SOURCE_CLOSURE_GENERATION_WORKFLOW.to_string()
}

fn assert_rejected(workflow: String) -> Result<(), String> {
    let graph = SourceClosureWorkflowGraph::new(
        &workflow,
        SOURCE_CLOSURE_CONSUMER_WORKFLOW,
        KLE_HOST_EFFECT_WORKFLOW,
    );
    ReleaseGateAudit::validate_source_closure_workflow_graph(&graph)
        .err()
        .map(|_| ())
        .ok_or_else(|| "expected source-anchor workflow mutation to be rejected".into())
}

fn validate_generation_workflow(workflow: &str) -> Result<(), String> {
    let graph = SourceClosureWorkflowGraph::new(
        workflow,
        SOURCE_CLOSURE_CONSUMER_WORKFLOW,
        KLE_HOST_EFFECT_WORKFLOW,
    );
    ReleaseGateAudit::validate_source_closure_workflow_graph(&graph)
}

fn assert_mutation_rejected(original: &str, mutated: String) -> Result<(), String> {
    validate_generation_workflow(original)
        .map_err(|error| format!("invalid source-anchor baseline: {error}"))?;
    if mutated == original {
        return Err("workflow mutation did not change the fixture".into());
    }
    assert_rejected(mutated)
}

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
    let reordered = reorder_catalog_steps(original)?;
    assert_mutation_rejected(original, reordered)
}

fn reorder_catalog_steps(original: &str) -> Result<String, String> {
    require_unique_reorder_markers(original)?;
    let emit_start = original
        .find("      - name: Emit source anchor catalog")
        .ok_or("emit marker missing")?;
    let annotation_start = original
        .find("      - name: Emit generic interaction annotation catalog")
        .ok_or("annotation marker missing")?;
    let chunks = catalog_step_chunks(&original[emit_start..annotation_start])?;
    Ok(format!(
        "{}{}{}{}{}",
        &original[..emit_start],
        chunks[1],
        chunks[0],
        chunks[2],
        &original[annotation_start..]
    ))
}

fn require_unique_reorder_markers(original: &str) -> Result<(), String> {
    for marker in [
        "      - name: Emit source anchor catalog",
        "      - name: Validate source anchor catalog",
        "      - name: Upload source anchor catalog",
        "      - name: Emit generic interaction annotation catalog",
    ] {
        if original.matches(marker).count() != 1 {
            return Err(format!(
                "source-anchor reorder expected one `{marker}` marker"
            ));
        }
    }
    Ok(())
}

fn catalog_step_chunks(
    emit: &str,
) -> Result<[&str; SOURCE_ANCHOR_CATALOG_STEP_CHUNK_COUNT], String> {
    let validation_start = emit
        .find("      - name: Validate source anchor catalog")
        .ok_or("validate marker missing")?;
    let upload_start = emit
        .find("      - name: Upload source anchor catalog")
        .ok_or("upload marker missing")?;
    Ok([
        &emit[..validation_start],
        &emit[validation_start..upload_start],
        &emit[upload_start..],
    ])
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

fn unguarded_validation(original: &str) -> Result<String, String> {
    replace_expected(
        original,
        "      - name: Validate source anchor catalog\n        working-directory:",
        "      - name: Validate source anchor catalog\n        if: always()\n        working-directory:",
        1,
    )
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

fn duplicate_validation_step(original: &str) -> Result<String, String> {
    replace_expected(
        original,
        "      - name: Validate source anchor catalog\n",
        "      - name: Validate source anchor catalog\n      - name: Validate source anchor catalog\n",
        1,
    )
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

fn validate_membership_review_upload(upload: &[&str]) -> Result<(), String> {
    ReleaseGateAudit::exact_trimmed_line(
        upload,
        "if: ${{ failure() && steps.source_membership_review.outcome == 'success' }}",
    )?;
    assert!(upload.iter().any(|line| {
        line.trim() == "name: source-closure-membership-review-${{ github.run_id }}-${{ github.run_attempt }}"
    }));
    Ok(())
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

fn replace_expected(
    original: &str,
    needle: &str,
    replacement: &str,
    expected_count: usize,
) -> Result<String, String> {
    let actual_count = original.matches(needle).count();
    if actual_count != expected_count {
        return Err(format!(
            "source-anchor mutation expected {expected_count} occurrences of `{needle}`, found {actual_count}"
        ));
    }
    let mutated = original.replace(needle, replacement);
    if mutated == original {
        Err(format!("source-anchor mutation did not change `{needle}`"))
    } else {
        Ok(mutated)
    }
}
