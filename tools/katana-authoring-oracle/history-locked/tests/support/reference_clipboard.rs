use egui::{
    Event,
    text::{CCursor, CCursorRange},
};

use super::reference_editor::{FrameObservation, ReferenceEditor, cursor};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const TEXT: &str = "A日本⭐️B";
const SELECTED: &str = "日本⭐️";
const START: usize = 1;
const END: usize = 5;
const EDITOR_ID: &str = "clipboard-reference";

fn selection() -> CCursorRange {
    CCursorRange::two(CCursor::new(START), CCursor::new(END))
}

fn observe(
    selection: CCursorRange,
    event: Event,
    interactive: bool,
) -> Result<FrameObservation, Box<dyn std::error::Error>> {
    let mut editor = ReferenceEditor::new(EDITOR_ID, TEXT, selection, interactive)?;
    editor.frame(vec![event])
}

#[test]
fn copy_emits_selected_unicode_once_and_preserves_text_and_selection() -> TestResult {
    let range = selection();
    let mut editor = ReferenceEditor::new(EDITOR_ID, TEXT, range, true)?;
    let result = editor.frame(vec![Event::Copy])?;
    assert_eq!(result.copied_texts, [SELECTED]);
    assert_eq!(result.text, TEXT);
    assert_eq!(result.cursor, range);
    assert!(!result.changed);
    assert!(editor.stable_frame()?.copied_texts.is_empty());
    Ok(())
}

#[test]
fn copy_and_cut_with_empty_selection_emit_no_clipboard_write() -> TestResult {
    for event in [Event::Copy, Event::Cut] {
        let result = observe(cursor(START), event, true)?;
        assert!(result.copied_texts.is_empty());
        assert_eq!(result.text, TEXT);
        assert_eq!(result.cursor, cursor(START));
        assert!(!result.changed);
    }
    Ok(())
}

#[test]
fn cut_emits_exact_unicode_and_removes_only_the_selection() -> TestResult {
    let result = observe(selection(), Event::Cut, true)?;
    assert_eq!(result.copied_texts, [SELECTED]);
    assert_eq!(result.text, "AB");
    assert_eq!(result.cursor, cursor(START));
    assert!(result.changed);
    Ok(())
}

#[test]
fn multiline_paste_replaces_the_selection_with_unicode_and_line_break() -> TestResult {
    let paste = "星⭐️\n次";
    let result = observe(selection(), Event::Paste(paste.into()), true)?;
    assert!(result.copied_texts.is_empty());
    assert_eq!(result.text, "A星⭐️\n次B");
    assert_eq!(result.cursor, cursor(START + paste.chars().count()));
    assert!(result.changed);
    Ok(())
}

#[test]
fn empty_paste_preserves_text_and_selection() -> TestResult {
    let range = selection();
    let result = observe(range, Event::Paste(String::new()), true)?;
    assert!(result.copied_texts.is_empty());
    assert_eq!(result.text, TEXT);
    assert_eq!(result.cursor, range);
    assert!(!result.changed);
    Ok(())
}

#[test]
fn noninteractive_editor_rejects_cut_and_paste() -> TestResult {
    for event in [Event::Cut, Event::Paste("変更".into())] {
        let result = observe(selection(), event, false)?;
        assert!(result.copied_texts.is_empty());
        assert_eq!(result.text, TEXT);
        assert!(!result.changed);
    }
    Ok(())
}
