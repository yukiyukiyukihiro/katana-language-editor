use super::super::{NATIVE, PREFLIGHT, STORYBOOK};
use super::{mutate, validate};
use crate::release_gate_sources::{JUSTFILE, RELEASE_WORKFLOW, TEST_AND_BUILD_WORKFLOW};

#[test]
fn d2_release_rejects_bypass_missing_proof_and_wrong_provenance() -> Result<(), String> {
    reject_release_dependency_changes()?;
    reject_release_attempt_provenance_changes()?;
    reject_release_proof_ordering()
}

fn reject_release_dependency_changes() -> Result<(), String> {
    for (before, after) in [
        (
            "needs: [source-closure, d2-native]",
            "needs: source-closure",
        ),
        ("needs: [source-closure, d2-native]", "needs: d2-native"),
        ("always() && (", "success() && ("),
        ("test \"$SOURCE_RESULT\" = success", "true"),
        ("test \"$NATIVE_RESULT\" = success", "true"),
        (
            "      - name: Verify D2 native publication proof",
            "      - name: Verify D2 native publication proof\n        if: false",
        ),
        (
            "      - name: Verify D2 native publication proof",
            "      - name: Verify D2 native publication proof\n        continue-on-error: true",
        ),
    ] {
        reject_release_mutation(before, after)?;
    }
    Ok(())
}

fn reject_release_attempt_provenance_changes() -> Result<(), String> {
    for (before, after) in [
        (
            "kle-d2-native-${{ github.run_id }}-${{ github.run_attempt }}",
            "kle-d2-native-previous-attempt",
        ),
        ("--run-id \"$GITHUB_RUN_ID\"", "--run-id 1"),
        ("--run-attempt \"$GITHUB_RUN_ATTEMPT\"", "--run-attempt 1"),
        (
            "--expected-sha \"$(git rev-parse HEAD)\"",
            "--expected-sha deadbeef",
        ),
        (
            "--expected-sha \"$(git rev-parse HEAD)\"",
            "--expected-sha \"$(git rev-parse HEAD)\" --in-job",
        ),
        (
            "          GH_TOKEN: ${{ github.token }}\n          D2_NATIVE_RECEIPT:",
            "          D2_NATIVE_RECEIPT:",
        ),
        (
            "          D2_NATIVE_RECEIPT: ${{ runner.temp }}/kle-d2-native-artifact/receipt.json",
            "          D2_NATIVE_RECEIPT: local-forged.json",
        ),
    ] {
        reject_release_mutation(before, after)?;
    }
    Ok(())
}

fn reject_release_mutation(before: &str, after: &str) -> Result<(), String> {
    let candidate = mutate(RELEASE_WORKFLOW, before, after)?;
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
    Ok(())
}

fn reject_release_proof_ordering() -> Result<(), String> {
    let proof = super::super::contract::RELEASE_PROOF;
    let missing = mutate(RELEASE_WORKFLOW, proof, "")?;
    assert!(
        validate(
            NATIVE,
            TEST_AND_BUILD_WORKFLOW,
            PREFLIGHT,
            &missing,
            STORYBOOK,
            JUSTFILE
        )
        .is_err()
    );
    reject_late_release_proof(&missing, proof)
}

fn reject_late_release_proof(missing: &str, proof: &str) -> Result<(), String> {
    let late = mutate(
        missing,
        "      - name: Create GitHub Release",
        &format!("{proof}\n\n      - name: Create GitHub Release"),
    )?;
    assert!(
        validate(
            NATIVE,
            TEST_AND_BUILD_WORKFLOW,
            PREFLIGHT,
            &late,
            STORYBOOK,
            JUSTFILE
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn d2_rejects_default_feature_and_local_gate_regressions() -> Result<(), String> {
    reject_storybook_native_feature_mutations()?;
    reject_justfile_release_gate_mutations()
}

fn reject_storybook_native_feature_mutations() -> Result<(), String> {
    let native = "native-acceptance = [\"katana-ui-core/native-ime-evidence\"]";
    for (before, after) in [
        ("default = []", "default = [\"native-acceptance\"]"),
        (native, "native-acceptance = []"),
        (native, "native-acceptance = [\"egui/default\"]"),
        (
            native,
            "native-acceptance = [\"katana-ui-core/native-ime-evidence\", \"egui/default\"]",
        ),
        (native, ""),
    ] {
        let manifest = mutate(STORYBOOK, before, after)?;
        assert!(
            validate(
                NATIVE,
                TEST_AND_BUILD_WORKFLOW,
                PREFLIGHT,
                RELEASE_WORKFLOW,
                &manifest,
                JUSTFILE
            )
            .is_err()
        );
    }
    Ok(())
}

fn reject_justfile_release_gate_mutations() -> Result<(), String> {
    reject_justfile_environment_mutations()?;
    reject_justfile_gate_invocation_mutations()
}

fn reject_justfile_environment_mutations() -> Result<(), String> {
    for (before, after) in [
        (
            "env_var_or_default(\"D2_NATIVE_RECEIPT\", \"\")",
            "env_var(\"D2_NATIVE_RECEIPT\")",
        ),
        (
            "KATANA_REPO := env_var_or_default(\"KATANA_REPO\", \"\")",
            "KATANA_REPO := env_var(\"KATANA_REPO\")",
        ),
    ] {
        reject_justfile_release_gate_mutation(before, after)?;
    }
    Ok(())
}

fn reject_justfile_gate_invocation_mutations() -> Result<(), String> {
    for (before, after) in [
        ("base-tests --jobs {{JOBS}}", "native --jobs {{JOBS}}"),
        (
            "${KLE_D2_LOCAL_EVIDENCE_DIR:-${TMPDIR:-/tmp}}",
            "${TMPDIR:-/tmp}",
        ),
        (
            "--fail-under-lines {{COVERAGE_MIN_LINES}}",
            "--fail-under-lines 63",
        ),
        ("    just d2-native-receipt-check\n", ""),
        (
            "--expected-sha \"$(git rev-parse HEAD)\"",
            "--expected-sha \"$(git rev-parse HEAD)\" --in-job",
        ),
    ] {
        reject_justfile_release_gate_mutation(before, after)?;
    }
    Ok(())
}

fn reject_justfile_release_gate_mutation(before: &str, after: &str) -> Result<(), String> {
    let justfile = mutate(JUSTFILE, before, after)?;
    assert!(
        validate(
            NATIVE,
            TEST_AND_BUILD_WORKFLOW,
            PREFLIGHT,
            RELEASE_WORKFLOW,
            STORYBOOK,
            &justfile
        )
        .is_err()
    );
    Ok(())
}
