use super::{CaseFixture, TestResult};
use crate::functional_cases::{ExpectedDocument, FunctionalCase, ORIGINAL};
use crate::functional_input::InputFailure;
use crate::functional_run::{FunctionalRunError, FunctionalRunState};
use crate::host_types::StorybookHost;
use crate::host_types_runtime::host_workspace::diagnostics::{DiagnosticRecord, Disposition};
use kle_storybook_host::{HostError, StorageError, WorkspaceEffectOutcome};

#[test]
fn real_invalid_regex_rejects_replace_without_document_mutation() -> TestResult {
    let mut fixture = CaseFixture::new()?;
    fixture
        .host
        .run_functional_case(FunctionalCase::InvalidRegex, &fixture.root)?;
    fixture.assert_owner()?;
    Ok(())
}

#[test]
fn no_matches_disable_replace_without_mutation_or_history() -> TestResult {
    let mut fixture = CaseFixture::new()?;
    fixture
        .host
        .run_functional_case(FunctionalCase::NoMatches, &fixture.root)?;
    fixture.assert_owner()?;
    Ok(())
}

#[test]
fn same_text_replace_all_is_not_a_revision_or_history_edit() -> TestResult {
    let mut fixture = CaseFixture::new()?;
    fixture
        .host
        .run_functional_case(FunctionalCase::SameTextReplacement, &fixture.root)?;
    fixture.assert_owner()?;
    Ok(())
}

#[test]
fn real_read_only_workspace_disables_replace_without_mutation() -> TestResult {
    let mut fixture = CaseFixture::read_only()?;
    fixture
        .host
        .run_functional_case(FunctionalCase::ReadOnlyReplacement, &fixture.root)?;
    fixture.assert_owner()?;
    Ok(())
}

#[test]
fn real_component_receipt_without_fs_owner_effect_cannot_satisfy_bold() -> TestResult {
    let fixture = CaseFixture::new()?;
    let mut component = StorybookHost::new()?;
    let context = egui::Context::default();
    let mut receipt = None;
    let output = context.run_ui(FunctionalRunState::input(), |ui| {
        egui::CentralPanel::default().show(ui, |ui| {
            receipt = Some(component.show_interactive(ui));
        });
    });
    output.drop_without_applying_deltas();
    assert!(receipt.ok_or("component frame missing")??.consumed_once());
    let effect = fixture.host.expect_document(
        "receipt is not an edit",
        &fixture.root,
        ExpectedDocument::BOLDED,
    );
    assert!(matches!(effect, Err(InputFailure::Effect { .. })));
    fixture.host.expect_case_disk(&fixture.root, ORIGINAL)?;
    fixture.assert_owner()?;
    Ok(())
}

#[test]
fn external_file_change_cannot_be_reported_as_a_successful_save() -> TestResult {
    let mut fixture = CaseFixture::new()?;
    let rejected_frame = reject_external_save(&mut fixture)?;
    assert_external_state(&fixture)?;
    let context = fixture.host.functional_context()?;
    let next_frame = context.cumulative_frame_nr();
    fixture.host.probe_functional_frame()?;
    assert!(context.cumulative_frame_nr() > next_frame);
    assert_eq!(
        assert_external_rejection(&fixture, rejected_frame)?,
        rejected_frame
    );
    assert_external_state(&fixture)?;
    fixture.assert_owner()?;
    Ok(())
}

fn reject_external_save(fixture: &mut CaseFixture) -> Result<u64, Box<dyn std::error::Error>> {
    fixture.host.check_bold_history(&fixture.root)?;
    assert_notice(&fixture.host, None)?;
    fixture.host.diagnostics.ensure_active()?;
    std::fs::write(fixture.root.join("document.md"), "external writer\n")?;
    let since = fixture.host.functional_context()?.cumulative_frame_nr();
    fixture.host.input_save()?;
    assert_external_rejection(fixture, since)
}

fn assert_external_rejection(
    fixture: &CaseFixture,
    since: u64,
) -> Result<u64, Box<dyn std::error::Error>> {
    fixture.host.diagnostics.ensure_active()?;
    let sample = fixture
        .host
        .diagnostics
        .latest_failure()
        .ok_or("missing Save rejection")?;
    assert_eq!(sample.disposition, Disposition::KnownFailure);
    match &sample.record {
        DiagnosticRecord::Effect {
            frame,
            outcome:
                WorkspaceEffectOutcome::OperationRejected(HostError::Storage(
                    StorageError::ExternalChange { path },
                )),
        } => {
            assert!(*frame >= since);
            assert_eq!(path, &fixture.root.join("document.md"));
            Ok(*frame)
        }
        _ => Err(format!("wrong Save rejection: {sample:?}").into()),
    }
}

fn assert_external_state(fixture: &CaseFixture) -> TestResult {
    fixture.host.expect_document(
        "external Save preserves buffer/history",
        &fixture.root,
        ExpectedDocument::REDO_BOLD,
    )?;
    fixture
        .host
        .expect_case_disk(&fixture.root, "external writer\n")?;
    let notice = format!(
        "document changed outside this host: {}",
        fixture.root.join("document.md").display(),
    );
    assert_notice(&fixture.host, Some(&notice))?;
    fixture.host.diagnostics.ensure_active()?;
    Ok(())
}

fn assert_notice(host: &StorybookHost, expected: Option<&str>) -> TestResult {
    let owner = host
        .workspace
        .as_ref()
        .ok_or("workspace")?
        .owner
        .try_borrow()?;
    assert_eq!(owner.view().document_error.as_deref(), expected);
    Ok(())
}

#[test]
fn functional_cli_case_cannot_succeed_with_only_the_b2_sequence() -> TestResult {
    let fixture = CaseFixture::new()?;
    let args = crate::args::StorybookArgs::parse(
        [
            "--interaction-check",
            "--functional-case",
            "bold-history",
            "--workspace-path",
            fixture.root.to_str().ok_or("path")?,
        ]
        .into_iter()
        .map(str::to_owned),
    )?;
    let result = crate::run(args);
    assert!(matches!(
        result
            .as_ref()
            .err()
            .and_then(|error| error.downcast_ref::<FunctionalRunError>()),
        Some(FunctionalRunError::Incomplete(
            crate::args::StorybookMode::InteractionCheck
        ))
    ));
    Ok(())
}
