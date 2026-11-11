use katana_ui_core::egui::text_command_surface::KucInteractionActionClass;

use super::{document::assert_document, selection::select_all, support::Session};

#[test]
fn actual_kuc_status_tracks_initial_bold_undo_in_document_ax_frames() -> Result<(), String> {
    let mut session = Session::new("日本語⭐️", false)?;
    let mut failures = Vec::new();
    observe_status(&mut session, "日本語⭐️", "Unmodified", &mut failures);
    select_all(&mut session)?;
    session.click("bold", KucInteractionActionClass::FloatingToolbar)?;
    assert_document(&session, "**日本語⭐️**", (2, 17), 2, (1, 0), true)?;
    observe_status(
        &mut session,
        "**日本語⭐️**",
        "Unsaved changes",
        &mut failures,
    );
    session.click("undo", KucInteractionActionClass::Toolbar)?;
    assert_document(&session, "日本語⭐️", (0, 15), 3, (0, 1), true)?;
    observe_status(&mut session, "日本語⭐️", "Unsaved changes", &mut failures);
    if failures.is_empty() {
        return Ok(());
    }
    Err(format!("actual KUC status AX observations: {failures:#?}"))
}

fn observe_status(session: &mut Session, text: &str, status: &str, failures: &mut Vec<String>) {
    if let Err(error) = session.assert_accesskit_text_and_status(text, status) {
        failures.push(format!("expected {status:?}: {error}"));
    }
}
