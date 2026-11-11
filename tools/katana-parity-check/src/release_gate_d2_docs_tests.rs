use super::super::{NATIVE, PREFLIGHT, STORYBOOK};
use super::{mutate, validate};
use crate::release_gate_sources::{JUSTFILE, RELEASE_WORKFLOW, TEST_AND_BUILD_WORKFLOW};

#[test]
fn d2_docs2_keeps_formal_quality_and_release_execution_routes() -> Result<(), String> {
    for (before, after) in [
        (
            "check: governance-test fmt-check check-types lint unit-test",
            "check: governance-test fmt-check check-types lint",
        ),
        (
            "pre-push-check: governance-test fmt-check check-types lint unit-test",
            "pre-push-check: governance-test fmt-check check-types lint",
        ),
        ("release-verify: check coverage", "release-verify: coverage"),
        ("release-verify: check coverage", "release-verify: check"),
        (
            "release-preflight-check: release-target-check pre-push-check coverage",
            "release-preflight-check: release-target-check coverage",
        ),
        ("    just release-verify\n", ""),
        ("base-tests --jobs {{JOBS}}", "native --jobs {{JOBS}}"),
    ] {
        rejected(&mutate(JUSTFILE, before, after)?);
    }
    Ok(())
}

fn rejected(justfile: &str) {
    assert!(
        validate(
            NATIVE,
            TEST_AND_BUILD_WORKFLOW,
            PREFLIGHT,
            RELEASE_WORKFLOW,
            STORYBOOK,
            justfile
        )
        .is_err()
    );
}
