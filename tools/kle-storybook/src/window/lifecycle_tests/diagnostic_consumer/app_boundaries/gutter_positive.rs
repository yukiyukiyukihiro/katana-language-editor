use super::requests::gutter_click;
use super::{AppCase, TestResult, WorkspaceLifecycle, input};
use crate::host_types_runtime::host_workspace::diagnostics::{DiagnosticRecord, DiagnosticSample};
use kle_storybook_host::WorkspaceEffectOutcome;

#[test]
fn app_show_interactive_gutter_click_is_nonterminal_and_preserves_document_state_integration()
-> TestResult {
    let mut case = AppCase::new()?;
    let initial_frame = case.successful(input())?;
    let point = initial_frame.gutter_point()?;
    let before_state = case.active_state()?;
    let before_document = std::fs::read(case.document())?;
    let before_sink = std::fs::read(case.sink())?;
    let before_delivered = case.host.diagnostics.delivered_count();
    let before_claimed = workspace(&case)?.reports.claimed_count;

    let (receipt, _) = case.interactive(gutter_click(point))?;
    let receipt = receipt?;
    assert!(receipt.consumed_once());
    assert_eq!(receipt.root_identity(), case.expected_root_identity());
    assert!(case.host.diagnostics.ensure_active().is_ok());
    assert_eq!(case.active_state()?, before_state);
    assert_eq!(std::fs::read(case.document())?, before_document);
    assert_eq!(workspace(&case)?.reports.claimed_count, before_claimed + 1);
    assert_delivery_delta(&case, &before_sink, before_delivered)?;

    case.successful(input())?;
    assert!(case.host.diagnostics.ensure_active().is_ok());
    assert_eq!(case.active_state()?, before_state);
    assert_eq!(std::fs::read(case.document())?, before_document);
    Ok(())
}

fn workspace(case: &AppCase) -> TestResult<&WorkspaceLifecycle> {
    case.host
        .workspace
        .as_ref()
        .ok_or_else(|| "workspace".into())
}

fn assert_delivery_delta(
    case: &AppCase,
    before_bytes: &[u8],
    before_delivered: usize,
) -> TestResult {
    let after_bytes = std::fs::read(case.sink())?;
    let appended = after_bytes
        .strip_prefix(before_bytes)
        .ok_or("diagnostic file prefix changed")?;
    let appended_samples = appended.iter().filter(|byte| **byte == b'\n').count();
    assert!(appended_samples > 0);
    if !appended.is_empty() {
        assert_eq!(appended.last(), Some(&b'\n'));
    }
    assert_eq!(
        case.host.diagnostics.delivered_count(),
        before_delivered + appended_samples
    );
    let delivered = case.host.diagnostics.delivered();
    assert!(delivered.len() >= appended_samples);
    assert_sample_bytes(appended, &delivered[delivered.len() - appended_samples..]);
    Ok(())
}

fn assert_sample_bytes(appended: &[u8], samples: &[&DiagnosticSample]) {
    let expected = samples
        .iter()
        .map(|sample| format!("{sample:?}\n"))
        .collect::<String>();
    assert_eq!(appended, expected.as_bytes());
    assert!(samples.iter().any(|sample| matches!(
        &sample.record,
        DiagnosticRecord::Effect {
            outcome: WorkspaceEffectOutcome::Applied,
            ..
        }
    )));
}
