use crate::release_gate::ReleaseGateAudit;
use crate::release_gate_source_closure_graph::SourceClosureWorkflowGraph;
use crate::release_gate_sources::{KLE_HOST_EFFECT_WORKFLOW, SOURCE_CLOSURE_CONSUMER_WORKFLOW};

const CHUNKS: usize = 3;

pub(super) fn fixture() -> String {
    crate::release_gate_sources::SOURCE_CLOSURE_GENERATION_WORKFLOW.to_string()
}

pub(super) fn validate_generation_workflow(workflow: &str) -> Result<(), String> {
    let graph = SourceClosureWorkflowGraph::new(
        workflow,
        SOURCE_CLOSURE_CONSUMER_WORKFLOW.as_str(),
        KLE_HOST_EFFECT_WORKFLOW,
    );
    ReleaseGateAudit::validate_source_closure_workflow_graph(&graph)
}

pub(super) fn assert_mutation_rejected(original: &str, mutated: String) -> Result<(), String> {
    validate_generation_workflow(original)
        .map_err(|error| format!("invalid source-anchor baseline: {error}"))?;
    if mutated == original {
        return Err("workflow mutation did not change the fixture".into());
    }
    let graph = SourceClosureWorkflowGraph::new(
        &mutated,
        SOURCE_CLOSURE_CONSUMER_WORKFLOW.as_str(),
        KLE_HOST_EFFECT_WORKFLOW,
    );
    ReleaseGateAudit::validate_source_closure_workflow_graph(&graph)
        .err()
        .map(|_| ())
        .ok_or_else(|| "expected source-anchor workflow mutation to be rejected".into())
}

pub(super) fn replace_expected(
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

pub(super) fn reorder_catalog_steps(original: &str) -> Result<String, String> {
    validate_catalog_markers(original)?;
    let emit_start = original
        .find("      - name: Emit source anchor catalog")
        .ok_or("emit marker missing")?;
    let annotation_start = original
        .find("      - name: Emit generic interaction annotation catalog")
        .ok_or("annotation marker missing")?;
    let emit = &original[emit_start..annotation_start];
    let (validation_start, upload_start) = catalog_step_ranges(emit)?;
    let chunks: [&str; CHUNKS] = [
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
        &original[annotation_start..]
    ))
}

fn validate_catalog_markers(original: &str) -> Result<(), String> {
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

fn catalog_step_ranges(emit: &str) -> Result<(usize, usize), String> {
    let validation_start = emit
        .find("      - name: Validate source anchor catalog")
        .ok_or("validate marker missing")?;
    let upload_start = emit
        .find("      - name: Upload source anchor catalog")
        .ok_or("upload marker missing")?;
    Ok((validation_start, upload_start))
}

pub(super) fn unguarded_validation(original: &str) -> Result<String, String> {
    replace_expected(
        original,
        "      - name: Validate source anchor catalog\n        working-directory:",
        "      - name: Validate source anchor catalog\n        if: always()\n        working-directory:",
        1,
    )
}

pub(super) fn duplicate_validation_step(original: &str) -> Result<String, String> {
    replace_expected(
        original,
        "      - name: Validate source anchor catalog\n",
        "      - name: Validate source anchor catalog\n      - name: Validate source anchor catalog\n",
        1,
    )
}

pub(super) fn validate_membership_review_upload(upload: &[&str]) -> Result<(), String> {
    ReleaseGateAudit::exact_trimmed_line(
        upload,
        "if: ${{ failure() && steps.source_membership_review.outcome == 'success' }}",
    )?;
    assert!(upload.iter().any(|line| line.trim() == "name: source-closure-membership-review-${{ github.run_id }}-${{ github.run_attempt }}"));
    Ok(())
}
