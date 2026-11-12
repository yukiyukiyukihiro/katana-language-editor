use egui::{Key, Modifiers, accesskit::Role};

use super::{assert_document, assert_selection_only, input::press_release_with_modifiers};
use crate::functional_editor::{selection::select_all, support::Session};

#[test]
fn shift_arrow_moves_the_focus_across_a_fixed_anchor_without_editing() -> Result<(), String> {
    let text = "alpha beta gamma";
    let mut session = Session::new(text, false)?;
    select_all(&mut session)?;
    press_release_with_modifiers(&mut session, Key::ArrowLeft, Modifiers::NONE)?;
    for _ in 0..8 {
        press_release_with_modifiers(&mut session, Key::ArrowRight, Modifiers::NONE)?;
    }
    assert_document(&session, text, (8, 8), 1, (0, 0), false)?;
    for (key, range) in [
        (Key::ArrowLeft, (8, 7)),
        (Key::ArrowRight, (8, 8)),
        (Key::ArrowRight, (8, 9)),
    ] {
        let events = press_release_with_modifiers(&mut session, key, Modifiers::SHIFT)?;
        assert_selection_only(&events, range)?;
        assert_document(&session, text, range, 1, (0, 0), false)?;
    }
    if session.accesskit_focus() != Some((Role::MultilineTextInput, Some("KLE functional editor")))
    {
        return Err("Shift+矢印で本文のフォーカスが外れた".into());
    }
    session.assert_accesskit_text(text)
}
