use egui::widgets::text_edit::TextEditState;
use egui::{Context, Id, RawInput, TextEdit, text::CCursor, text_selection::CCursorRange};
use katana_language_editor::editing::ByteSelection;

#[path = "text_edit_selection/fixtures.rs"]
mod fixtures;
#[path = "text_edit_selection/replacement.rs"]
mod replacement;
use fixtures::CASES;

const AFTER_REPLACEMENT_FRAME_TIME: f64 = 3.0;

struct SelectionCase {
    name: &'static str,
    before: &'static str,
    after: &'static str,
    cursor: (usize, usize),
    expected_cursor: (usize, usize),
    before_selection: ByteSelection,
    expected_selection: ByteSelection,
}

struct LiveEdit {
    ctx: Context,
    id: Id,
    text: String,
}

fn frame(edit: &mut LiveEdit, time: f64, phase: &str) -> Result<(), String> {
    let mut has_focus = false;
    let id = edit.id;
    let ctx = &edit.ctx;
    let text = &mut edit.text;
    let output = ctx.run_ui(
        RawInput {
            time: Some(time),
            ..Default::default()
        },
        |ui| {
            has_focus = TextEdit::multiline(text)
                .id(id)
                .show(ui)
                .response
                .has_focus();
        },
    );
    output.drop_without_applying_deltas();
    if has_focus {
        Ok(())
    } else {
        Err(format!("{} TextEdit focus was not retained", phase))
    }
}

fn actual_range(ctx: &Context, id: Id) -> Result<CCursorRange, String> {
    TextEditState::load(ctx, id)
        .and_then(|state| state.cursor.char_range())
        .ok_or_else(|| "real TextEdit cursor range is missing".to_owned())
}

fn byte_selection(text: &str, range: CCursorRange) -> Result<ByteSelection, String> {
    let byte_at = |index| {
        text.char_indices()
            .map(|(byte_index, _)| byte_index)
            .chain(std::iter::once(text.len()))
            .nth(index)
            .ok_or_else(|| "real TextEdit cursor exceeds the text".to_owned())
    };
    Ok(ByteSelection::new(
        byte_at(range.secondary.index.0)?,
        byte_at(range.primary.index.0)?,
    ))
}

fn assert_cursor(range: CCursorRange, expected: (usize, usize), phase: &str) {
    assert_eq!(range.primary.index.0, expected.0, "{} primary", phase);
    assert_eq!(range.secondary.index.0, expected.1, "{} secondary", phase);
}

fn initialize(case: &SelectionCase) -> Result<LiveEdit, String> {
    let edit = LiveEdit {
        ctx: Context::default(),
        id: Id::new(("selection-preservation", case.name)),
        text: case.before.to_owned(),
    };
    edit.ctx.memory_mut(|memory| memory.request_focus(edit.id));
    let mut edit = edit;
    frame(&mut edit, 1.0, "initial")?;
    Ok(edit)
}

fn set_and_check_before(edit: &mut LiveEdit, case: &SelectionCase) -> Result<(), String> {
    let mut state = TextEditState::load(&edit.ctx, edit.id)
        .ok_or_else(|| "real TextEdit state is missing".to_owned())?;
    state.cursor.set_char_range(Some(CCursorRange {
        primary: CCursor::new(case.cursor.0),
        secondary: CCursor::new(case.cursor.1),
        h_pos: None,
    }));
    state.store(&edit.ctx, edit.id);
    frame(edit, 2.0, "before")?;
    let actual = actual_range(&edit.ctx, edit.id)?;
    assert_cursor(actual, case.cursor, case.name);
    assert_eq!(edit.text, case.before, "{} before text", case.name);
    assert_eq!(
        byte_selection(case.before, actual)?,
        case.before_selection,
        "{} literal before anchor/focus",
        case.name
    );
    Ok(())
}

fn check_after(edit: &mut LiveEdit, case: &SelectionCase) -> Result<(), String> {
    frame(edit, AFTER_REPLACEMENT_FRAME_TIME, "after")?;
    assert_eq!(edit.text, case.after, "{} after text", case.name);
    let actual = actual_range(&edit.ctx, edit.id)?;
    assert_cursor(actual, case.expected_cursor, case.name);
    let before_selection = case.before_selection;
    let core_selection = before_selection
        .preserve_character_indices(case.before, case.after)
        .map_err(|error| error.to_string())?;
    assert_eq!(
        core_selection, case.expected_selection,
        "{} literal expected byte endpoints",
        case.name
    );
    assert_eq!(
        byte_selection(case.after, actual)?,
        core_selection,
        "{} KLE vs TextEdit",
        case.name
    );
    Ok(())
}

fn run_case(case: &SelectionCase) -> Result<(), String> {
    let mut edit = initialize(case)?;
    set_and_check_before(&mut edit, case)?;
    edit.text = case.after.to_owned();
    check_after(&mut edit, case)
}

#[test]
fn japanese_primary_left_of_secondary() -> Result<(), String> {
    run_case(&CASES[0])
}

#[test]
fn japanese_primary_right_of_secondary() -> Result<(), String> {
    run_case(&CASES[1])
}

#[test]
fn variation_selector_internal_boundary() -> Result<(), String> {
    run_case(&CASES[2])
}

#[test]
fn zwj_internal_boundary() -> Result<(), String> {
    run_case(&CASES[3])
}

#[test]
fn crlf_boundaries() -> Result<(), String> {
    run_case(&CASES[4])
}

#[test]
fn truncate_one_endpoint() -> Result<(), String> {
    run_case(&CASES[5])
}

#[test]
fn truncate_both_endpoints() -> Result<(), String> {
    run_case(&CASES[6])
}

#[test]
fn empty_to_expansion() -> Result<(), String> {
    run_case(&CASES[7])
}

#[test]
fn same_text() -> Result<(), String> {
    run_case(&CASES[8])
}
