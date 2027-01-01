use crate::release_gate::ReleaseGateAudit;
use crate::release_gate_sources::RELEASE_WORKFLOW;

fn assert_error_contains(result: Result<(), String>, expected: &str) -> Result<(), String> {
    match result {
        Ok(()) => Err(format!("expected error containing {expected}, got Ok")),
        Err(error) if error.contains(expected) => Ok(()),
        Err(error) => Err(format!("expected error containing {expected}, got {error}")),
    }
}

#[test]
fn native_ime_publication_step_is_required_and_cannot_skip_verification() -> Result<(), String> {
    let label = "      - name: Verify three-OS native IME publication proof";
    let lines = RELEASE_WORKFLOW.lines().collect::<Vec<_>>();
    ReleaseGateAudit::validate_native_ime_publication_step(&lines)?;
    for (workflow, message) in [
        (
            RELEASE_WORKFLOW.replacen(label, "      - name: Optional proof", 1),
            "exactly one",
        ),
        (
            RELEASE_WORKFLOW.replacen(label, &format!("{label}\n        if: false"), 1),
            "unconditional",
        ),
        (
            RELEASE_WORKFLOW.replacen("\"$KLE_IME_TRIGGER_SHA\"", "\"$GITHUB_SHA\"", 1),
            "same-run",
        ),
    ] {
        assert_ne!(workflow, RELEASE_WORKFLOW);
        let lines = workflow.lines().collect::<Vec<_>>();
        assert_error_contains(
            ReleaseGateAudit::validate_native_ime_publication_step(&lines),
            message,
        )?;
    }
    Ok(())
}

#[test]
fn release_workflow_requires_same_run_source_closure_handoff() -> Result<(), String> {
    let workflow =
        RELEASE_WORKFLOW.replace("    needs: [source-closure, d2-native, native-ime]\n", "");
    let lines = workflow.lines().collect::<Vec<_>>();
    let result = ReleaseGateAudit::validate_release_source_closure_handoff_from_lines(&lines);
    assert_error_contains(result, "needs: [source-closure, d2-native, native-ime]")
}

#[test]
fn release_workflow_requires_release_predicate_for_source_closure() -> Result<(), String> {
    let workflow = RELEASE_WORKFLOW.replacen(
        "(github.event_name == 'workflow_dispatch' && github.ref == 'refs/heads/master' && github.ref_protected) || (",
        "github.event_name == 'workflow_dispatch' || (",
        1,
    );
    assert_ne!(workflow, RELEASE_WORKFLOW);
    let lines = workflow.lines().collect::<Vec<_>>();
    let result = ReleaseGateAudit::validate_release_source_closure_handoff_from_lines(&lines);
    assert_error_contains(
        result,
        "Release source-closure must use the release predicate",
    )
}

#[test]
fn release_workflow_requires_immutable_checkout_for_source_closure_evidence() -> Result<(), String>
{
    let workflow = RELEASE_WORKFLOW.replace("ref: ${{ github.sha }}", "ref: master");
    let lines = workflow.lines().collect::<Vec<_>>();
    let result = ReleaseGateAudit::validate_release_source_closure_handoff_from_lines(&lines);
    assert_error_contains(result, "immutable triggering commit")
}

#[test]
fn release_workflow_rejects_source_closure_artifact_from_another_run() -> Result<(), String> {
    let workflow = RELEASE_WORKFLOW.replace(
        "source-closure-assembled-${{ github.run_id }}-${{ github.run_attempt }}",
        "source-closure-assembled-stale-run",
    );
    let lines = workflow.lines().collect::<Vec<_>>();
    let result = ReleaseGateAudit::validate_release_source_closure_handoff_from_lines(&lines);
    assert_error_contains(
        result,
        "source-closure-assembled-${{ github.run_id }}-${{ github.run_attempt }}",
    )
}

#[test]
fn release_workflow_rejects_source_closure_artifact_without_attempt() -> Result<(), String> {
    let workflow = RELEASE_WORKFLOW.replace(
        "source-closure-assembled-${{ github.run_id }}-${{ github.run_attempt }}",
        "source-closure-assembled-${{ github.run_id }}",
    );
    let lines = workflow.lines().collect::<Vec<_>>();
    let result = ReleaseGateAudit::validate_release_source_closure_handoff_from_lines(&lines);
    assert_error_contains(
        result,
        "source-closure-assembled-${{ github.run_id }}-${{ github.run_attempt }}",
    )
}

#[test]
fn release_workflow_rejects_release_check_before_source_closure_download() -> Result<(), String> {
    let download = "      - name: Download validated source-closure evidence\n        uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2\n        with:\n          name: source-closure-assembled-${{ github.run_id }}-${{ github.run_attempt }}\n          path: katana-language-editor\n\n";
    let without_download = RELEASE_WORKFLOW.replace(download, "");
    let reordered = without_download.replace(
        "      - name: Create release tag\n",
        &format!("{download}      - name: Create release tag\n"),
    );
    let lines = reordered.lines().collect::<Vec<_>>();
    let result = ReleaseGateAudit::validate_release_source_closure_handoff_from_lines(&lines);
    assert_error_contains(result, "before release-check")
}

#[test]
fn release_kuc_checkout_matches_the_workspace_before_publication() -> Result<(), String> {
    let heading = "      - name: Checkout katana-ui-core";
    let tag = format!("ref: v{}", ReleaseGateAudit::workspace_kuc_version()?);
    let source = "repository: yukiyukiyukihiro/katana-ui-core";
    check_kuc(RELEASE_WORKFLOW)?;
    for (from, to) in [
        (tag.as_str(), "ref: v0.9.0".to_owned()),
        (tag.as_str(), "ref: master".into()),
        (source, "repository: HiroyukiFuruno/katana-ui-core".into()),
        (heading, format!("{heading}\n        if: false")),
        (heading, format!("{heading}\n{heading}")),
        (heading, "      - name: Missing KUC".into()),
    ] {
        let changed = RELEASE_WORKFLOW.replacen(from, &to, 1);
        assert_ne!(changed, RELEASE_WORKFLOW);
        assert!(check_kuc(&changed).is_err(), "{to}");
    }
    let late = RELEASE_WORKFLOW.replacen(
        heading,
        &format!("      - name: Release check\n{heading}"),
        1,
    );
    assert_error_contains(check_kuc(&late), "precede Release check")?;
    Ok(())
}

fn check_kuc(workflow: &str) -> Result<(), String> {
    let lines = workflow.lines().collect::<Vec<_>>();
    let release = ReleaseGateAudit::job_section(&lines, "release")?;
    ReleaseGateAudit::validate_release_kuc_checkout(release)
}
