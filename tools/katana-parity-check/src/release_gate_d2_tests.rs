use super::{NATIVE, PREFLIGHT, STORYBOOK};

#[path = "release_gate_d2_support.rs"]
mod support;
use support::{
    OPTIONAL_CALLER_MUTATIONS, mutate, mutate_nth, reject_caller_mutation,
    reject_native_execution_changes, reject_native_identity_changes, validate,
};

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

#[test]
fn d2_callers_reject_optional_native_and_skipped_success_aggregates() -> Result<(), String> {
    for (before, after) in OPTIONAL_CALLER_MUTATIONS {
        reject_caller_mutation(true, before, after)?;
        reject_caller_mutation(false, before, after)?;
    }
    Ok(())
}

#[test]
fn release_rejects_manual_dispatch_from_unprotected_refs() -> Result<(), String> {
    let protected = "github.event_name == 'workflow_dispatch' && github.ref == 'refs/heads/master' && github.ref_protected";
    let unprotected =
        "github.event_name == 'workflow_dispatch' && github.ref == 'refs/heads/master'";
    for occurrence in 0..4 {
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
