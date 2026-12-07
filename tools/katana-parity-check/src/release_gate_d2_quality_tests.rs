use super::super::{NATIVE, PREFLIGHT, STORYBOOK};
use super::{mutate, validate};
use crate::release_gate_sources::{JUSTFILE, RELEASE_WORKFLOW, TEST_AND_BUILD_WORKFLOW};

fn rejected(ci: &str, preflight: &str) {
    assert!(validate(NATIVE, ci, preflight, RELEASE_WORKFLOW, STORYBOOK, JUSTFILE).is_err());
}

#[test]
fn d2_quality_rejects_ci_aggregate_cycle() -> Result<(), String> {
    let ci = mutate(
        TEST_AND_BUILD_WORKFLOW,
        "  quality:\n",
        "  quality:\n    needs: test\n",
    )?;
    rejected(&ci, PREFLIGHT);
    Ok(())
}

#[test]
fn d2_quality_rejects_preflight_aggregate_cycle() -> Result<(), String> {
    let preflight = mutate(
        PREFLIGHT,
        "  quality:\n",
        "  quality:\n    needs: preflight\n",
    )?;
    rejected(TEST_AND_BUILD_WORKFLOW, &preflight);
    Ok(())
}

#[test]
fn d2_quality_rejects_windows_matrix_removal() -> Result<(), String> {
    let ci = mutate(
        TEST_AND_BUILD_WORKFLOW,
        "os: [macos-latest, ubuntu-latest, windows-latest]",
        "os: [macos-latest, ubuntu-latest]",
    )?;
    rejected(&ci, PREFLIGHT);
    Ok(())
}

#[test]
fn d2_quality_rejects_false_preflight_quality_gate() -> Result<(), String> {
    let preflight = mutate(
        PREFLIGHT,
        "      - name: Quality gate\n",
        "      - name: Quality gate\n        if: false\n",
    )?;
    rejected(TEST_AND_BUILD_WORKFLOW, &preflight);
    Ok(())
}

#[test]
fn d2_quality_rejects_job_conditions_and_missing_or_unknown_jobs() -> Result<(), String> {
    for (before, after) in [
        ("  quality:\n", "  quality:\n    if: false\n"),
        ("  quality:\n", "  quality:\n    if: success()\n"),
        ("  quality:\n", "  optional-quality:\n"),
    ] {
        rejected(&mutate(TEST_AND_BUILD_WORKFLOW, before, after)?, PREFLIGHT);
        rejected(TEST_AND_BUILD_WORKFLOW, &mutate(PREFLIGHT, before, after)?);
    }
    for tail in [
        "\n  unknown:\n    runs-on: ubuntu-latest\n",
        "\n  quality:\n    runs-on: ubuntu-latest\n",
    ] {
        rejected(&format!("{TEST_AND_BUILD_WORKFLOW}{tail}"), PREFLIGHT);
        rejected(TEST_AND_BUILD_WORKFLOW, &format!("{PREFLIGHT}{tail}"));
    }
    Ok(())
}

#[test]
fn d2_quality_rejects_missing_or_skipped_ci_steps() -> Result<(), String> {
    for name in [
        "Check types",
        "Check formatting",
        "Run Windows format check",
        "Run linter",
        "Run AST linter",
        "Run tests",
        "Run Linux tests",
        "Compare Markdown semantics with fixed KatanA",
        "Run Issue and cleanup policy tests",
        "Run coverage",
    ] {
        let anchor = format!("      - name: {name}\n");
        let missing = mutate(
            TEST_AND_BUILD_WORKFLOW,
            &anchor,
            "      - name: Removed gate\n",
        )?;
        rejected(&missing, PREFLIGHT);
        let skipped = mutate(
            TEST_AND_BUILD_WORKFLOW,
            &anchor,
            &format!("{anchor}        if: false\n"),
        )?;
        rejected(&skipped, PREFLIGHT);
    }
    Ok(())
}

#[test]
fn d2_quality_rejects_missing_clear_active_evidence_and_weakened_upload_condition()
-> Result<(), String> {
    let missing_clear_active = mutate(
        TEST_AND_BUILD_WORKFLOW,
        "          KLE_TAB_GROUP_CLEAR_ACTIVE_EVIDENCE_DIR: ${{ runner.temp }}/kle-tab-group-media-${{ github.run_id }}-${{ github.run_attempt }}-clear-active\n",
        "",
    )?;
    rejected(&missing_clear_active, PREFLIGHT);

    let missing_transfer = mutate(
        TEST_AND_BUILD_WORKFLOW,
        "          KLE_TAB_GROUP_TRANSFER_EVIDENCE_DIR: ${{ runner.temp }}/kle-tab-group-media-${{ github.run_id }}-${{ github.run_attempt }}-transfer\n",
        "",
    )?;
    rejected(&missing_transfer, PREFLIGHT);

    let omitted_transfer_upload = mutate(
        TEST_AND_BUILD_WORKFLOW,
        "            ${{ runner.temp }}/kle-tab-group-media-${{ github.run_id }}-${{ github.run_attempt }}-transfer\n",
        "",
    )?;
    rejected(&omitted_transfer_upload, PREFLIGHT);

    let weakened_upload = mutate(
        TEST_AND_BUILD_WORKFLOW,
        "      - name: Upload verified tab group media evidence\n        if: success()\n",
        "      - name: Upload verified tab group media evidence\n        if: always()\n",
    )?;
    rejected(&weakened_upload, PREFLIGHT);
    Ok(())
}

#[test]
fn d2_quality_rejects_missing_ungroup_capture_or_upload() -> Result<(), String> {
    for anchor in [
        "          KLE_TAB_GROUP_UNGROUP_EVIDENCE_DIR: ${{ runner.temp }}/kle-tab-group-media-${{ github.run_id }}-${{ github.run_attempt }}-ungroup\n",
        "            ${{ runner.temp }}/kle-tab-group-media-${{ github.run_id }}-${{ github.run_attempt }}-ungroup\n",
    ] {
        let missing = mutate(TEST_AND_BUILD_WORKFLOW, anchor, "")?;
        rejected(&missing, PREFLIGHT);
    }
    Ok(())
}

#[test]
fn d2_quality_rejects_preflight_release_condition_and_command_weakening() -> Result<(), String> {
    reject_preflight_command_mutations()?;
    reject_release_checkout_mutation()
}

fn reject_preflight_command_mutations() -> Result<(), String> {
    for (before, after) in [
        (
            "run: xvfb-run --auto-servernum --server-args=\"-screen 0 1280x1024x24 -nolisten tcp\" just pre-push-check",
            "run: just help",
        ),
        (
            "      - name: Quality gate\n",
            "      - name: Removed quality gate\n",
        ),
        (
            "      - name: Release preflight\n        if: github.event_name == 'workflow_dispatch' || startsWith(github.head_ref, 'release/v')",
            "      - name: Release preflight\n        if: false",
        ),
        (
            "      - name: Release preflight\n",
            "      - name: Removed release preflight\n",
        ),
        (
            "if: github.event_name == 'workflow_dispatch' || startsWith(github.head_ref, 'release/v')",
            "if: false",
        ),
        (
            "run: xvfb-run --auto-servernum --server-args=\"-screen 0 1280x1024x24 -nolisten tcp\" just VERSION=\"${{ steps.version.outputs.version }}\" release-preflight-check",
            "run: just VERSION=\"${{ steps.version.outputs.version }}\" help",
        ),
    ] {
        rejected(TEST_AND_BUILD_WORKFLOW, &mutate(PREFLIGHT, before, after)?);
    }
    Ok(())
}

fn reject_release_checkout_mutation() -> Result<(), String> {
    rejected(
        TEST_AND_BUILD_WORKFLOW,
        &mutate(
            PREFLIGHT,
            "ref: ${{ github.sha }}",
            "ref: ${{ github.event.pull_request.head.sha }}",
        )?,
    );
    Ok(())
}

#[test]
fn d2_quality_rejects_stale_or_moving_katana_ui_core_refs() -> Result<(), String> {
    for stale_ref in [
        "ref: v0.4.2",
        "ref: v0.4.4",
        "ref: v0.5.1",
        "ref: v0.6.0",
        "ref: master",
    ] {
        let preflight = mutate(PREFLIGHT, "ref: v0.7.8", stale_ref)?;
        rejected(TEST_AND_BUILD_WORKFLOW, &preflight);
    }
    Ok(())
}
