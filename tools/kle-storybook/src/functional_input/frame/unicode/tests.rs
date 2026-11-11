use super::super::ObservedFrame;
use crate::functional_cases::{FunctionalCase, ORIGINAL, SECONDARY};
use crate::functional_input::InputFailure;
use crate::functional_run::FunctionalRunState;
use crate::host_types::StorybookHost;
use std::fs;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;
const STAR: (usize, usize) = (9, 15);
const CONTROL: (usize, usize) = (18, 21);
const ORIGINAL_PREFIX: (usize, usize) = (0, 8);

fn host() -> TestResult<(tempfile::TempDir, StorybookHost)> {
    let directory = tempfile::tempdir()?;
    fs::write(directory.path().join("document.md"), ORIGINAL)?;
    fs::write(directory.path().join("second.md"), SECONDARY)?;
    let host = StorybookHost::functional_workspace(directory.path())?;
    Ok((directory, host))
}

fn frame(host: &mut StorybookHost) -> Result<ObservedFrame<()>, InputFailure> {
    host.input_observed_frame(FunctionalRunState::input(), |_| Ok(()))
}

#[test]
fn retained_kuc_receipt_matches_summary_and_keeps_actual_frame_serial() -> TestResult {
    let (_directory, mut host) = host()?;
    let first = frame(&mut host)?;
    let receipt = first.receipts.last().ok_or("pass receipt missing")?;
    let raw = receipt.forwarding_receipt();
    assert_eq!(raw.root_identity(), receipt.root_identity());
    assert_eq!(raw.state_revision(), receipt.state_revision());
    assert_eq!(
        raw.correlation_fingerprint(),
        receipt.correlation_fingerprint()
    );
    assert_eq!(
        raw.event_batch_fingerprint(),
        receipt.event_batch_fingerprint()
    );
    assert_eq!(raw.event_cardinality(), receipt.event_cardinality());
    assert!(raw.consumed_once());
    let second = frame(&mut host)?;
    let next = second
        .receipts
        .last()
        .ok_or("next pass receipt missing")?
        .forwarding_receipt();
    assert_eq!(next.root_identity(), raw.root_identity());
    assert!(next.frame_serial() > raw.frame_serial());
    Ok(())
}

#[test]
fn actual_kuc_observation_rejects_an_older_receipt_from_the_same_editor() -> TestResult {
    let (_directory, mut host) = host()?;
    let first = frame(&mut host)?;
    let old = first
        .receipts
        .last()
        .ok_or("pass receipt missing")?
        .forwarding_receipt();
    let current = frame(&mut host)?;
    let star = current.closed.observe_unicode(STAR)?;
    let control = current.closed.observe_unicode(CONTROL)?;
    let error = star
        .native_observations(&control, old, ORIGINAL_PREFIX)
        .err()
        .ok_or("old frame receipt accepted")?;
    assert!(
        error.to_string().contains("receipt binding mismatch"),
        "{error}"
    );
    Ok(())
}

#[test]
fn reversed_star_and_outline_control_are_not_normalized_into_a_passing_glyph() -> TestResult {
    let (_directory, mut host) = host()?;
    let current = frame(&mut host)?;
    let result = current.unicode_observations(&host, CONTROL, STAR, ORIGINAL_PREFIX);
    let error = result.err().ok_or("reversed glyph ranges accepted")?;
    assert!(matches!(&error, InputFailure::Unicode(_)));
    assert!(
        error.to_string().contains("distinct exact scalar ranges"),
        "{error}"
    );
    Ok(())
}

#[test]
fn actual_editor_synthetic_commit_uses_kuc_unicode_observation_not_a_dedicated_surface()
-> TestResult {
    let (directory, mut host) = host()?;
    host.run_functional_case(
        FunctionalCase::SyntheticUnicodeObservation,
        directory.path(),
    )?;
    host.expect_case_disk(directory.path(), ORIGINAL)?;
    Ok(())
}
