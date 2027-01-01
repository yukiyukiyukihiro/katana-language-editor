use egui::widgets::text_edit::TextEditState;
use egui::{Context, Event, Id, Key, Modifiers, RawInput, TextEdit, text_selection::CCursorRange};

#[derive(Debug)]
pub(super) struct Snapshot {
    pub(super) text: String,
    pub(super) cursor: CCursorRange,
    pub(super) can_undo: bool,
    pub(super) can_redo: bool,
    pub(super) has_focus: bool,
    pub(super) in_flux: bool,
}

pub(super) fn frame(
    ctx: &Context,
    id: Id,
    text: &mut String,
    time: f64,
    events: Vec<Event>,
) -> Result<Snapshot, String> {
    let input = RawInput {
        time: Some(time),
        events,
        ..Default::default()
    };
    let mut has_focus = false;
    let output = ctx.run_ui(input, |ui| {
        has_focus = TextEdit::multiline(text)
            .id(id)
            .show(ui)
            .response
            .has_focus();
    });
    output.drop_without_applying_deltas();
    snapshot(ctx, id, text, has_focus)
}

fn snapshot(ctx: &Context, id: Id, text: &str, has_focus: bool) -> Result<Snapshot, String> {
    let state = TextEditState::load(ctx, id).ok_or_else(|| "TextEdit state missing".to_owned())?;
    let undoer = state.undoer();
    let cursor = state
        .cursor
        .char_range()
        .ok_or_else(|| "TextEdit cursor missing".to_owned())?;
    let current = (cursor, text.to_owned());
    Ok(Snapshot {
        text: text.to_owned(),
        cursor,
        can_undo: undoer.has_undo(&current),
        can_redo: undoer.has_redo(&current),
        has_focus,
        in_flux: undoer.is_in_flux(),
    })
}

pub(super) fn type_a() -> Event {
    Event::Text("a".to_owned())
}

pub(super) fn command_z() -> Event {
    Event::Key {
        key: Key::Z,
        physical_key: Some(Key::Z),
        pressed: true,
        repeat: false,
        modifiers: Modifiers::COMMAND,
    }
}

pub(super) fn setup_typed(ctx: &Context, id: Id, text: &mut String) -> Result<(), String> {
    ctx.memory_mut(|memory| memory.request_focus(id));
    if !frame(ctx, id, text, 1.0, Vec::new())?.has_focus {
        return Err("requested TextEdit focus was not granted".to_owned());
    }
    let typed = frame(ctx, id, text, 2.0, vec![type_a()])?;
    if typed.text != "a" || typed.cursor != CCursorRange::one(egui::text::CCursor::new(1)) {
        return Err("actual TextEdit input or cursor state missing".to_owned());
    }
    Ok(())
}

// WHY: 保存失敗の証明と混同せず、外部本文変更後の実TextEditの履歴だけを比較する。
pub(super) fn external_body_change(
    ctx: &Context,
    id: Id,
    text: &mut String,
    time: f64,
) -> Result<(), String> {
    *text = "server".to_owned();
    if frame(ctx, id, text, time, Vec::new())?.text != "server" {
        return Err("external body was not visible".to_owned());
    }
    Ok(())
}

pub(super) fn add_checkpoint(ctx: &Context, id: Id, text: &str) -> Result<(), String> {
    let mut state =
        TextEditState::load(ctx, id).ok_or_else(|| "TextEdit state missing".to_owned())?;
    let cursor = state
        .cursor
        .char_range()
        .ok_or_else(|| "TextEdit cursor missing".to_owned())?;
    let before = (cursor, text.to_owned());
    let mut undoer = state.undoer();
    undoer.add_undo(&before);
    state.set_undoer(undoer);
    state.store(ctx, id);
    Ok(())
}

pub(super) fn undo(
    ctx: &Context,
    id: Id,
    text: &mut String,
    time: f64,
) -> Result<Snapshot, String> {
    frame(ctx, id, text, time, vec![command_z()])
}
