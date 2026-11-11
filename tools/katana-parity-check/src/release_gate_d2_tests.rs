use super::{NATIVE, PREFLIGHT, STORYBOOK};

#[path = "release_gate_d2_docs_tests.rs"]
mod docs_tests;
#[path = "release_gate_d2_provenance_tests.rs"]
mod provenance_tests;
#[path = "release_gate_d2_quality_tests.rs"]
mod quality_tests;
#[path = "release_gate_d2_release_tests.rs"]
mod release_tests;
use crate::release_gate::ReleaseGateAudit;
use crate::release_gate_sources::{JUSTFILE, RELEASE_WORKFLOW, TEST_AND_BUILD_WORKFLOW};

const OPTIONAL_CALLER_MUTATIONS: &[(&str, &str)] = &[
    (
        "    uses: ./.github/workflows/d2-native-acceptance.yml",
        "    uses: ./.github/workflows/source-closure.yml",
    ),
    (
        "    uses: ./.github/workflows/d2-native-acceptance.yml",
        "    if: false\n    uses: ./.github/workflows/d2-native-acceptance.yml",
    ),
    ("needs: [quality, d2-native]", "needs: [quality]"),
    ("if: ${{ always() }}", "if: ${{ success() }}"),
    ("test \"$NATIVE_RESULT\" = success", "true"),
    ("test \"$QUALITY_RESULT\" = success", "true"),
    ("needs.d2-native.result", "needs.quality.result"),
];

fn validate(
    native: &str,
    ci: &str,
    preflight: &str,
    release: &str,
    manifest: &str,
    justfile: &str,
) -> Result<(), String> {
    ReleaseGateAudit::validate_d2_native_sources(native, ci, preflight, release, manifest, justfile)
}

fn mutate(source: &str, before: &str, after: &str) -> Result<String, String> {
    if !source.contains(before) {
        return Err(format!("negative source test anchor missing: {before}"));
    }
    Ok(source.replacen(before, after, 1))
}

fn mutate_nth(
    source: &str,
    before: &str,
    after: &str,
    occurrence: usize,
) -> Result<String, String> {
    let start = source
        .match_indices(before)
        .nth(occurrence)
        .map(|(index, _)| index)
        .ok_or_else(|| format!("negative source test occurrence missing: {before}"))?;
    let mut candidate = source.to_owned();
    candidate.replace_range(start..start + before.len(), after);
    Ok(candidate)
}

#[test]
fn d2_wiring_accepts_complete_source_contract() -> Result<(), String> {
    ReleaseGateAudit::validate_d2_native_wiring()
}

#[test]
fn d2_native_rejects_missing_skipped_or_weakened_steps() -> Result<(), String> {
    reject_native_identity_changes()?;
    reject_native_execution_changes()?;
    assert!(
        validate(
            "",
            TEST_AND_BUILD_WORKFLOW,
            PREFLIGHT,
            RELEASE_WORKFLOW,
            STORYBOOK,
            JUSTFILE
        )
        .is_err()
    );
    Ok(())
}

fn reject_native_identity_changes() -> Result<(), String> {
    for (before, after) in [
        ("        id: native-execution\n", ""),
        ("        id: native-verification\n", ""),
        (
            "        id: native-execution\n",
            "        id: native-execution\n        if: false\n",
        ),
        (
            "        id: native-verification\n",
            "        id: native-verification\n        if: cancelled()\n",
        ),
        ("    runs-on: macos-latest", "    runs-on: self-hosted"),
        (
            "    runs-on: macos-latest",
            "    runs-on: ${{ inputs.runner }}",
        ),
        (
            "  workflow_call:",
            "  workflow_call:\n    inputs:\n      command:\n        type: string",
        ),
        ("    name: D2 Native Copy", "    name: Optional native"),
        ("          ref: ${{ github.sha }}", "          ref: master"),
    ] {
        reject_native_mutation(before, after)?;
    }
    Ok(())
}

fn reject_native_execution_changes() -> Result<(), String> {
    reject_native_runtime_changes()?;
    reject_native_receipt_changes()
}

fn reject_native_runtime_changes() -> Result<(), String> {
    for (before, after) in [
        (
            "--all-targets --all-features --locked --no-run",
            "--all-targets --locked --no-run",
        ),
        ("--jobs 1 --receipt", "--jobs 2 --receipt"),
        (
            "        id: native-execution",
            "        id: native-execution\n        continue-on-error: true",
        ),
        (
            "          KLE_D2_NATIVE_ISOLATED: '1'",
            "          KLE_D2_NATIVE_ISOLATED: '0'",
        ),
        (
            "          KLE_D2_NATIVE_RUNNER_ENVIRONMENT: github-hosted",
            "          KLE_D2_NATIVE_RUNNER_ENVIRONMENT: self-hosted",
        ),
    ] {
        reject_native_mutation(before, after)?;
    }
    Ok(())
}

fn reject_native_receipt_changes() -> Result<(), String> {
    for (before, after) in [
        (
            "--expected-sha \"$(git rev-parse HEAD)\"",
            "--expected-sha stale",
        ),
        (
            "kle-d2-native-${{ github.run_id }}-${{ github.run_attempt }}",
            "kle-d2-native-old-run",
        ),
        (
            "          if-no-files-found: error",
            "          if-no-files-found: ignore",
        ),
    ] {
        reject_native_mutation(before, after)?;
    }
    Ok(())
}

fn reject_native_mutation(before: &str, after: &str) -> Result<(), String> {
    let candidate = mutate(NATIVE, before, after)?;
    assert!(
        validate(
            &candidate,
            TEST_AND_BUILD_WORKFLOW,
            PREFLIGHT,
            RELEASE_WORKFLOW,
            STORYBOOK,
            JUSTFILE
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn d2_callers_reject_optional_native_and_skipped_success_aggregates() -> Result<(), String> {
    for (before, after) in OPTIONAL_CALLER_MUTATIONS {
        reject_caller_mutation(true, before, after)?;
        reject_caller_mutation(false, before, after)?;
    }
    Ok(())
}

fn reject_caller_mutation(is_ci: bool, before: &str, after: &str) -> Result<(), String> {
    let original = if is_ci {
        TEST_AND_BUILD_WORKFLOW
    } else {
        PREFLIGHT
    };
    let candidate = mutate(original, before, after)?;
    let (ci, preflight) = if is_ci {
        (candidate.as_str(), PREFLIGHT)
    } else {
        (TEST_AND_BUILD_WORKFLOW, candidate.as_str())
    };
    assert!(validate(NATIVE, ci, preflight, RELEASE_WORKFLOW, STORYBOOK, JUSTFILE).is_err());
    Ok(())
}

#[test]
fn release_rejects_manual_dispatch_from_unprotected_refs() -> Result<(), String> {
    let protected = "github.event_name == 'workflow_dispatch' && github.ref == 'refs/heads/master' && github.ref_protected";
    let unprotected =
        "github.event_name == 'workflow_dispatch' && github.ref == 'refs/heads/master'";
    for occurrence in 0..3 {
        let candidate = mutate_nth(RELEASE_WORKFLOW, protected, unprotected, occurrence)?;
        assert!(
            validate(
                NATIVE,
                TEST_AND_BUILD_WORKFLOW,
                PREFLIGHT,
                &candidate,
                STORYBOOK,
                JUSTFILE
            )
            .is_err()
        );
    }
    Ok(())
}
