use katana_language_editor_egui::KucRootBindingReceipt;
use katana_ui_core::egui::text_command_surface::{
    KucInteractionActionClass, KucInteractionLocator, KucInteractionLocatorError,
    KucInteractionSelector,
};

use super::support::{Session, input};

#[test]
fn actual_kuc_input_is_applied_once_across_forced_relayout() -> Result<(), String> {
    let mut session = super::body_input::focused_body()?;
    let root_identity = observed_root_identity(&session)?;
    let mut callbacks = 0;
    let mut undo_available = None;
    session.force_relayout(true);

    session.frame(input(vec![egui::Event::Text("ok".into())]), |locator| {
        callbacks += 1;
        undo_available = Some(probe_undo(locator));
    })?;

    assert_multipass_receipts(
        session.last_frame_passes(),
        session.last_frame_receipts(),
        &root_identity,
    )?;
    assert_final_callback(callbacks, undo_available)?;
    super::document::assert_document(&session, "ok", (2, 2), 2, (1, 0), true)?;
    session.accessibility().assert_text("ok")?;
    let after = session.state();
    session.frame(input(Vec::new()), |_| {})?;
    if session.state() != after {
        return Err("idle frame repeated the input effect".into());
    }
    session.accessibility().assert_text("ok")
}

fn probe_undo(locator: &KucInteractionLocator) -> Result<(), KucInteractionLocatorError> {
    locator
        .begin_click(KucInteractionSelector::new(
            "undo",
            KucInteractionActionClass::Toolbar,
        ))
        .map(|_| ())
}

fn assert_final_callback(
    callbacks: usize,
    undo_available: Option<Result<(), KucInteractionLocatorError>>,
) -> Result<(), String> {
    if callbacks != 1 {
        return Err(format!(
            "final-layout callback count was {callbacks}, expected 1"
        ));
    }
    if !matches!(undo_available, Some(Ok(()))) {
        return Err(format!(
            "final locator did not expose newly enabled Undo: {undo_available:?}"
        ));
    }
    Ok(())
}

#[test]
fn actual_kuc_root_is_rebound_on_each_forced_relayout_pass() -> Result<(), String> {
    let text = "日本語⭐️";
    let mut session = Session::new(text, false)?;
    session.frame(input(Vec::new()), |_| {})?;
    let root_identity = observed_root_identity(&session)?;
    let before = session.state();
    session.force_relayout(true);

    session.frame(input(Vec::new()), |_| {})?;

    assert_multipass_receipts(
        session.last_frame_passes(),
        session.last_frame_receipts(),
        &root_identity,
    )?;
    session.accessibility().assert_text(text)?;
    if session.state() != before {
        return Err("empty multipass frame changed document state".into());
    }
    Ok(())
}

fn assert_multipass_receipts(
    passes: usize,
    receipts: &[KucRootBindingReceipt],
    expected_root: &str,
) -> Result<(), String> {
    if passes < 2 {
        return Err(format!("egui did not multipass: passes={passes}"));
    }
    if receipts.len() != passes {
        return Err(format!(
            "expected one actual KUC receipt per pass: passes={passes}, receipts={}",
            receipts.len()
        ));
    }

    assert_receipts(receipts, expected_root)
}

fn observed_root_identity(session: &Session) -> Result<String, String> {
    let identity = session
        .last_frame_receipts()
        .first()
        .ok_or("retained root did not provide a baseline receipt")?
        .root_identity();
    if identity.is_empty() {
        return Err("retained root identity is empty".into());
    }
    Ok(identity.to_owned())
}

fn assert_receipts(receipts: &[KucRootBindingReceipt], expected_root: &str) -> Result<(), String> {
    let mut previous_revision = 0;
    for (index, receipt) in receipts.iter().enumerate() {
        if !receipt.consumed_once() {
            return Err(format!("receipt {index} was not consumed exactly once"));
        }
        if receipt.root_identity() != expected_root {
            return Err(format!("receipt {index} belongs to a different root"));
        }
        let revision = receipt.presentation_revision();
        if revision <= previous_revision {
            return Err(format!(
                "presentation revisions are not strictly increasing: previous={previous_revision}, current={revision}"
            ));
        }
        previous_revision = revision;
    }

    Ok(())
}
