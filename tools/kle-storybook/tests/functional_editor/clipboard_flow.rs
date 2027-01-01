use egui::Event;
use katana_ui_core::{
    egui::text_command_surface::KucInteractionActionClass,
    text_surface::TextSurfaceClipboardOperation,
};

use super::{
    body_input::{
        INSERTED, assert_clipboard_request, assert_pasted, focused_system_clipboard_body, send,
    },
    document::assert_document,
    selection::select_all,
};

#[test]
fn actual_kuc_system_clipboard_copy_cut_paste_undo_redo() -> Result<(), String> {
    let _source = copied_source()?;
    let mut target = focused_system_clipboard_body("seed")?;
    verify_paste_and_cut(&mut target)?;
    verify_paste_and_history(&mut target)
}

fn copied_source() -> Result<super::support::Session, String> {
    let mut source = focused_system_clipboard_body(INSERTED)?;
    let source_state = source.state();
    let copied = send(&mut source, Event::Copy)?;
    assert_clipboard_request(&copied, TextSurfaceClipboardOperation::Copy, 0, 15)?;
    assert_document(&source, INSERTED, (0, 15), 1, (0, 0), false)?;
    if source.state() != source_state {
        return Err("Copy changed the source session document state".into());
    }
    Ok(source)
}

fn verify_paste_and_cut(target: &mut super::support::Session) -> Result<(), String> {
    let pasted = send(target, Event::Paste("deliberately ignored".into()))?;
    assert_pasted(target, &pasted)?;

    select_all(target)?;
    let cut = send(target, Event::Cut)?;
    assert_clipboard_request(&cut, TextSurfaceClipboardOperation::Cut, 0, 15)?;
    assert_document(target, "", (0, 0), 3, (2, 0), true)?;
    target.assert_accesskit_text("")
}

fn verify_paste_and_history(target: &mut super::support::Session) -> Result<(), String> {
    let pasted_again = send(target, Event::Paste("also ignored".into()))?;
    assert_clipboard_request(&pasted_again, TextSurfaceClipboardOperation::Paste, 0, 0)?;
    assert_document(target, INSERTED, (15, 15), 4, (3, 0), true)?;
    target.assert_accesskit_text(INSERTED)?;

    target.click("undo", KucInteractionActionClass::Toolbar)?;
    assert_document(target, "", (0, 0), 5, (2, 1), true)?;
    target.assert_accesskit_text("")?;
    target.click("redo", KucInteractionActionClass::Toolbar)?;
    assert_document(target, INSERTED, (15, 15), 6, (3, 0), true)?;
    target.assert_accesskit_text(INSERTED)
}
