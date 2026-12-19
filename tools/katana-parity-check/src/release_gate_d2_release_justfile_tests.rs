use super::{JUSTFILE, NATIVE, PREFLIGHT, RELEASE_WORKFLOW, STORYBOOK, TEST_AND_BUILD_WORKFLOW};
use super::{mutate, validate};

pub(super) fn reject_justfile_release_gate_mutations() -> Result<(), String> {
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
