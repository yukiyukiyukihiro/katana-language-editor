use super::{
    DOCUMENT_COUNT, Fixture, LAST_PENDING_INDEX, MIDDLE_PENDING_INDEX, OPEN_QUEUE_INPUT_INDICES,
    TestResult,
};
use kle_storybook_host::{
    ActiveDocumentView, DocumentSelectionOutcome, SaveOutcome, SaveStage, SelectionIntent,
};

#[test]
fn popped_item_repaints_on_real_save_failure_and_later_frame_continues() -> TestResult {
    let mut fixture = Fixture::new()?;
    fixture.enqueue(OPEN_QUEUE_INPUT_INDICES)?;
    let settings = fixture.directory.path().join("settings.json");
    std::fs::rename(&settings, fixture.directory.path().join("settings.saved"))?;
    std::fs::create_dir(&settings)?;
    let context = egui::Context::default();
    fixture.frame(&context, true)?;
    fixture.assert_last_repaint(true)?;
    fixture.assert_last_save_failure()?;
    assert_eq!(
        fixture.pending()?,
        fixture.paths[MIDDLE_PENDING_INDEX..DOCUMENT_COUNT]
    );
    fixture.frame(&context, false)?;
    assert_eq!(
        fixture.pending()?,
        fixture.paths[LAST_PENDING_INDEX..DOCUMENT_COUNT]
    );
    Ok(())
}

impl Fixture {
    fn assert_last_save_failure(&self) -> TestResult {
        let samples = self.poll_samples()?;
        let report = samples
            .last()
            .ok_or("poll")?
            .operation
            .as_ref()
            .map_err(|error| *error)?;
        let selection = report.outcome.selection.as_ref().ok_or("selection")?;
        assert!(matches!(
            selection.outcome,
            DocumentSelectionOutcome::AppendedUnloaded
        ));
        let save = selection
            .append_save
            .as_ref()
            .ok_or("append save")?
            .as_ref()
            .map_err(Clone::clone)?;
        assert!(
            save.attempts
                .iter()
                .any(|attempt| attempt.stage == SaveStage::SettingsWrite
                    && matches!(attempt.outcome, SaveOutcome::Failed(_)))
        );
        Ok(())
    }
}

#[test]
fn background_missing_is_unloaded_then_foreground_load_failure_is_nonfatal() -> TestResult {
    let mut fixture = Fixture::new()?;
    std::fs::rename(
        &fixture.paths[2],
        fixture.directory.path().join("missing.saved"),
    )?;
    fixture.enqueue(&[1, 2])?;
    let context = egui::Context::default();
    fixture.frame(&context, false)?;
    {
        let workspace = fixture.app.host.workspace.as_ref().ok_or("workspace")?;
        let result = workspace
            .owner
            .try_borrow_mut()?
            .select_document(&fixture.paths[2], SelectionIntent::Foreground)?;
        assert!(matches!(
            result.outcome.outcome,
            DocumentSelectionOutcome::RetainedUnloaded(_)
        ));
        assert!(matches!(
            workspace.owner.try_borrow()?.view().active,
            ActiveDocumentView::Unloaded { .. }
        ));
    }
    fixture.frame(&context, true)?;
    assert_eq!(fixture.poll_count(), 2);
    Ok(())
}

#[test]
fn closing_all_documents_keeps_same_window_alive_in_noactive_state() -> TestResult {
    let mut fixture = Fixture::new()?;
    let context = egui::Context::default();
    fixture.frame(&context, false)?;
    fixture
        .app
        .host
        .workspace
        .as_ref()
        .ok_or("workspace")?
        .owner
        .try_borrow_mut()?
        .force_close_document(0)?;
    fixture.frame(&context, true)?;
    assert_eq!(fixture.owner()?.view().active, ActiveDocumentView::None);
    assert_eq!(fixture.app.frames_rendered, 2);
    Ok(())
}
