use super::super::*;
use super::{driver, fixtures};
use katana_language_editor_egui::{
    BeforeInputError, EguiTextCommandSurfaceEditorError, HostProjectionBindingError,
    KucRootBindingError,
};
use katana_ui_core::egui::text_command_surface::{KucUiSelectionObservation, KucUiSelectionPhase};
use std::{cell::RefCell, fs, rc::Rc};

#[test]
fn artifact_observer_refusal_precedes_input_writer_and_forwarding() -> TestResult {
    let mut fixture = fixtures::Prepared::new("拒否前⭐️")?;
    let mut observer = |observation: KucUiSelectionObservation| {
        assert_eq!(observation.phase(), KucUiSelectionPhase::BeforeInput);
        assert_eq!(observation.snapshot(), Some(&fixture.initial));
        assert_eq!(fixture.host.state(), fixture.before);
        Err::<(), _>("refused")
    };
    let passes = driver::run(
        &fixture.context,
        &mut fixture.editor,
        fixture.directory.path(),
        "refusal",
        fixtures::input("適用禁止"),
        &mut observer,
    );
    assert_refusals(passes)?;
    assert_eq!(fixture.host.state(), fixture.before);
    assert_eq!(fs::read_dir(fixture.directory.path())?.count(), 0);
    Ok(())
}

#[test]
fn artifact_writer_failure_follows_observer_without_input_or_forwarding() -> TestResult {
    let mut fixture = fixtures::Prepared::new("writer前⭐️")?;
    let target = fixture.directory.path().join("blocked");
    fs::write(&target, b"original bytes")?;
    let mut observed = 0;
    let mut observer = |observation: KucUiSelectionObservation| {
        observed += 1;
        assert_eq!(observation.phase(), KucUiSelectionPhase::BeforeInput);
        if observed == 1 {
            assert_eq!(observation.snapshot(), Some(&fixture.initial));
        }
        assert_eq!(fixture.host.state(), fixture.before);
        Ok::<(), &'static str>(())
    };
    let passes = driver::run(
        &fixture.context,
        &mut fixture.editor,
        &target,
        "writer",
        fixtures::input("適用禁止"),
        &mut observer,
    );
    let pass_count = passes.len();
    assert_artifact_failures(passes)?;
    assert_eq!(observed, pass_count);
    assert_eq!(fs::read(&target)?, b"original bytes");
    assert_eq!(fixture.host.state(), fixture.before);
    Ok(())
}

#[test]
fn provider_owner_borrow_failure_precedes_artifact_observer_and_writer() -> TestResult {
    let fixture = support::workspace_fixture()?;
    let owner = Rc::new(RefCell::new(fixture.owner));
    let mut editor =
        EguiTextCommandSurfaceEditor::new(WorkspaceLeaseProvider::new(Rc::clone(&owner)))
            .map_err(fixtures::debug_error)?;
    let before = fixture.host.state();
    let directory = tempfile::tempdir()?;
    let guard = owner.borrow_mut();
    let mut observed = 0;
    let mut observer = |_| {
        observed += 1;
        Ok::<(), &'static str>(())
    };
    let passes = driver::run(
        &support::context(),
        &mut editor,
        directory.path(),
        "borrow",
        fixtures::input("未適用"),
        &mut observer,
    );
    assert_owner_failures(passes)?;
    drop(guard);
    assert_eq!(observed, 0);
    assert_eq!(fixture.host.state(), before);
    assert_eq!(fs::read_dir(directory.path())?.count(), 0);
    Ok(())
}

fn assert_refusals<ProviderError: std::fmt::Debug>(
    passes: Vec<driver::Pass<ProviderError>>,
) -> TestResult {
    assert!(!passes.is_empty());
    for pass in passes {
        assert!(!pass.dispatched);
        assert!(matches!(
            pass.result,
            Err(BeforeInputError::Observer("refused"))
        ));
    }
    Ok(())
}

fn assert_artifact_failures<ProviderError: std::fmt::Debug>(
    passes: Vec<driver::Pass<ProviderError>>,
) -> TestResult {
    assert!(!passes.is_empty());
    for pass in passes {
        assert!(!pass.dispatched);
        assert!(matches!(
            pass.result,
            Err(BeforeInputError::Frame(
                EguiTextCommandSurfaceEditorError::Binding(HostProjectionBindingError::Frame(
                    KucRootBindingError::Artifact(_)
                ))
            ))
        ));
    }
    Ok(())
}

fn assert_owner_failures(
    passes: Vec<driver::Pass<kle_storybook_host::WorkspaceProjectionError>>,
) -> TestResult {
    assert!(!passes.is_empty());
    for pass in passes {
        assert!(!pass.dispatched);
        assert!(matches!(
            pass.result,
            Err(BeforeInputError::Frame(
                EguiTextCommandSurfaceEditorError::Binding(
                    katana_language_editor_egui::HostProjectionBindingError::Provider(
                        katana_language_editor::HostProjectionProviderError::Provider(
                            kle_storybook_host::WorkspaceProjectionError::OwnerBorrow
                        )
                    )
                )
            ))
        ));
    }
    Ok(())
}
