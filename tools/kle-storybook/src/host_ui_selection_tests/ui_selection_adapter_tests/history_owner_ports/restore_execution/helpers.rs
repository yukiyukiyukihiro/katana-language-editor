#![cfg(test)]

use super::*;

const RENEWED: f64 = 101.0;

pub(super) fn prepare_ab(fixture: &mut Fixture) -> TestResult {
    fixture.input(FIRST, vec![egui::Event::Text("a".into())])?;
    fixture.input(RAPID, vec![egui::Event::Text("b".into())])?;
    assert_eq!(fixture.host.state().text, "ab");
    assert_eq!(
        (fixture.host.state().undo_len, fixture.host.state().redo_len),
        (1, 0)
    );
    Ok(())
}

pub(super) fn renew_source_observation(fixture: &mut Fixture) -> TestResult {
    let lease = fixture
        .provider
        .synchronize_lease()
        .map_err(adapter_error)?;
    {
        let _prepared = fixture
            .editor
            .prepare_ui_selection_restore_with_lease(lease)
            .map_err(adapter_error)?;
    }
    let snapshot = fixture
        .editor
        .ui_selection_before_input()
        .snapshot()
        .cloned()
        .ok_or("renewed source UI missing")?;
    fixture
        .host
        .observe_history_before(RENEWED, fixture.binding, snapshot)?;
    Ok(())
}

pub(super) fn fresh_same_host_editor(
    fixture: &mut Fixture,
) -> TestResult<Box<EguiTextCommandSurfaceEditor<WorkspaceLeaseProvider>>> {
    let mut editor = Box::new(
        EguiTextCommandSurfaceEditor::new(fixture.provider.clone()).map_err(adapter_error)?,
    );
    capture(&fixture.context, &mut editor)?;
    renew_source_observation(fixture)?;
    let lease = fixture
        .provider
        .synchronize_lease()
        .map_err(adapter_error)?;
    {
        let _prepared = editor
            .prepare_ui_selection_restore_with_lease(lease)
            .map_err(adapter_error)?;
    }
    let _before = editor
        .ui_selection_before_input()
        .snapshot()
        .cloned()
        .ok_or("foreign root UI missing")?;
    Ok(editor)
}

pub(super) fn adapter_error(value: impl std::fmt::Debug) -> std::io::Error {
    std::io::Error::other(format!("{value:?}"))
}

pub(super) fn before_snapshot(
    editor: &EguiTextCommandSurfaceEditor<WorkspaceLeaseProvider>,
) -> TestResult<katana_ui_core::egui::text_command_surface::KucUiSelectionSnapshot> {
    editor
        .ui_selection_before_input()
        .snapshot()
        .cloned()
        .ok_or_else(|| "actual before UI missing".into())
}
