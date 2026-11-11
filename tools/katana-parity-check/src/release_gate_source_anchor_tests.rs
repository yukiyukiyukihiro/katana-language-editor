use crate::release_gate::ReleaseGateAudit;

fn fixture() -> String {
    crate::release_gate_sources::SOURCE_CLOSURE_WORKFLOW.to_string()
}

fn assert_rejected(workflow: String) -> Result<(), String> {
    let lines = workflow.lines().collect::<Vec<_>>();
    ReleaseGateAudit::validate_source_closure_native_host_contract_from_lines(&lines)
        .err()
        .map(|_| ())
        .ok_or_else(|| "expected source-anchor workflow mutation to be rejected".into())
}

fn assert_mutation_rejected(original: &str, mutated: String) -> Result<(), String> {
    if mutated == original {
        return Err("workflow mutation did not change the fixture".into());
    }
    assert_rejected(mutated)
}

#[test]
fn source_anchor_workflow_contract_accepts_current_workflow() -> Result<(), String> {
    let lines = fixture().lines().map(str::to_owned).collect::<Vec<_>>();
    let refs = lines.iter().map(String::as_str).collect::<Vec<_>>();
    ReleaseGateAudit::validate_source_closure_native_host_contract_from_lines(&refs)
}

#[test]
fn source_anchor_workflow_rejects_missing_and_reordered_steps() -> Result<(), String> {
    let original = fixture();
    assert_mutation_rejected(
        &original,
        original.replace(
            "      - name: Emit source anchor catalog",
            "      - name: Skip source anchor catalog",
        ),
    )?;
    assert_reordered_catalog_steps_rejected(&original)
}

fn assert_reordered_catalog_steps_rejected(original: &str) -> Result<(), String> {
    let reordered = reorder_catalog_steps(original)?;
    assert_mutation_rejected(original, reordered)
}

fn reorder_catalog_steps(original: &str) -> Result<String, String> {
    let emit_start = original
        .find("      - name: Emit source anchor catalog")
        .ok_or("emit marker missing")?;
    let annotation_start = original
        .find("      - name: Emit generic interaction annotation catalog")
        .ok_or("annotation marker missing")?;
    let emit = &original[emit_start..annotation_start];
    let rest = &original[annotation_start..];
    let validation_start = emit
        .find("      - name: Validate source anchor catalog")
        .ok_or("validate marker missing")?;
    let upload_start = emit
        .find("      - name: Upload source anchor catalog")
        .ok_or("upload marker missing")?;
    let chunks = [
        &emit[..validation_start],
        &emit[validation_start..upload_start],
        &emit[upload_start..],
    ];
    Ok(format!(
        "{}{}{}{}{}",
        &original[..emit_start],
        chunks[1],
        chunks[0],
        chunks[2],
        rest
    ))
}

#[test]
fn source_anchor_workflow_rejects_authority_output_and_skip_mutations() -> Result<(), String> {
    let original = fixture();
    for mutated in [
        original.replace("source-collection/source-closure.json", "other/source-closure.json"),
        original.replace("source-anchor-catalog.json", "wrong-catalog.json"),
        original.replace("          cargo run --locked -p katana-parity-check -- source-closure validate-source-anchors", "          echo skip && cargo run --locked -p katana-parity-check -- source-closure validate-source-anchors"),
        original.replace("      - name: Validate source anchor catalog\n        working-directory:", "      - name: Validate source anchor catalog\n        if: always()\n        working-directory:"),
    ] {
        assert_mutation_rejected(&original, mutated)?;
    }
    Ok(())
}

#[test]
fn source_anchor_workflow_rejects_upload_target_mismatch() -> Result<(), String> {
    let original = fixture();
    assert_mutation_rejected(&original, original.replace(
        "path: katana-language-editor/target/source-closure/${{ env.SOURCE_CLOSURE_RUN_ID }}/source-anchor-catalog.json",
        "path: katana-language-editor/target/source-closure/other/source-anchor-catalog.json",
    ))
}

#[test]
fn source_anchor_workflow_rejects_extra_shell_and_duplicate_fields() -> Result<(), String> {
    let original = fixture();
    for mutated in [
        original.replace(
            "        run: >-\n          cargo run --locked -p katana-parity-check -- source-closure emit-source-anchors",
            "        env:\n          EXTRA: true\n        run: >-\n          cargo run --locked -p katana-parity-check -- source-closure emit-source-anchors",
        ),
        original.replace(
            "          cargo run --locked -p katana-parity-check -- source-closure validate-source-anchors",
            "          echo skip\n          cargo run --locked -p katana-parity-check -- source-closure validate-source-anchors",
        ),
        original.replace(
            "          path: katana-language-editor/target/source-closure/${{ env.SOURCE_CLOSURE_RUN_ID }}/source-anchor-catalog.json\n          if-no-files-found:",
            "          path: katana-language-editor/target/source-closure/${{ env.SOURCE_CLOSURE_RUN_ID }}/source-anchor-catalog.json\n          path: other/catalog.json\n          if-no-files-found:",
        ),
        original.replace(
            "      - name: Validate source anchor catalog\n",
            "      - name: Validate source anchor catalog\n      - name: Validate source anchor catalog\n",
        ),
    ] {
        assert_mutation_rejected(&original, mutated)?;
    }
    Ok(())
}

#[test]
fn membership_review_upload_is_scoped_to_failed_source_collection() -> Result<(), String> {
    let workflow = fixture();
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
