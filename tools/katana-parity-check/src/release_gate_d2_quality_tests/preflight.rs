use super::{PREFLIGHT, TEST_AND_BUILD_WORKFLOW, mutate, rejected};

#[test]
fn d2_quality_rejects_preflight_release_condition_and_command_weakening() -> Result<(), String> {
    reject_preflight_command_mutations()?;
    reject_release_checkout_mutation()
}

#[test]
fn d2_quality_rejects_ordinary_pr_gate_mutations() -> Result<(), String> {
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
            "if: github.event_name == 'pull_request' && !startsWith(github.head_ref, 'release/v')",
            "if: github.event_name == 'pull_request' && startsWith(github.head_ref, 'release/v')",
        ),
    ] {
        rejected(TEST_AND_BUILD_WORKFLOW, &mutate(PREFLIGHT, before, after)?);
    }
    Ok(())
}

fn reject_preflight_command_mutations() -> Result<(), String> {
    for (before, after) in [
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
        "ref: v0.7.8",
        "ref: v0.8.3",
        "ref: v0.8.4",
        "ref: v0.9.0",
        "ref: v0.9.1",
        "ref: v0.9.2",
        "ref: v0.9.3",
        "ref: v0.10.0",
        "ref: master",
    ] {
        let preflight = mutate(PREFLIGHT, "ref: v0.11.0", stale_ref)?;
        rejected(TEST_AND_BUILD_WORKFLOW, &preflight);
    }
    Ok(())
}
