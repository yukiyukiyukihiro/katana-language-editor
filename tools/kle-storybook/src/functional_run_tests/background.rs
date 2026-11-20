use super::{ActiveDocumentView, StorybookHost, TestResult};

/* WHY: 固定参照のpending openはbackground登録で、foregroundの文書と本文を切り替えない。 */
pub(super) fn assert_single_background_registration(
    owner: &kle_storybook_host::WorkspaceAppOwner,
    opened: &std::path::Path,
    first: &std::path::Path,
    second: &std::path::Path,
) -> TestResult {
    let view = owner.view();
    assert_eq!(view.pending, vec![second.to_owned()]);
    assert!(
        matches!(view.active, ActiveDocumentView::Text { path, state } if path.as_path() == opened && state.text == "opened")
    );
    let background = view
        .documents
        .iter()
        .find(|document| document.path.as_path() == first)
        .ok_or("pending background document was not registered")?;
    assert!(!background.loaded);
    assert_eq!(std::fs::read_to_string(first)?, "first");
    Ok(())
}

pub(super) fn render_discarded_shared_frame(host: &mut StorybookHost) -> TestResult {
    let context = host.functional_context()?;
    let mut requested = false;
    let mut error = None;
    let mut capture = crate::host_types_runtime::CapturedPasses::default();
    let output = context.run_ui(crate::functional_run::FunctionalRunState::input(), |ui| {
        if let Err(failure) = host.capture_functional_pass(ui, &mut capture) {
            error = Some(failure);
        }
        if !requested {
            requested = true;
            ui.ctx()
                .request_discard("verify shared pending-document ownership");
        }
    });
    let completed = output.platform_output.num_completed_passes;
    output.drop_without_applying_deltas();
    if let Some(error) = error {
        host.projection.cancel_unforwarded();
        return Err(error.into());
    }
    host.finish_captured(capture, completed, None)?;
    Ok(())
}
