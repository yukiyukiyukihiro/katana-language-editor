use egui::{Event, ImeEvent, accesskit::Role};
use katana_ui_core::{
    atom::TextAreaEvent,
    text_surface::{TextSurfaceClipboardOperation, TextSurfaceEvent},
};

use super::{
    document::assert_document,
    selection::select_all,
    support::{Session, input},
};
use kle_storybook_host::FunctionalEditorHost;

pub(super) const ORIGINAL: &str = "seed";
pub(super) const INSERTED: &str = "日本語⭐️";

pub(super) fn focused_body() -> Result<Session, String> {
    let mut session = Session::new(ORIGINAL, false)?;
    select_all(&mut session)?;
    assert_unchanged(&session)?;
    if session.accesskit_focus() != Some((Role::MultilineTextInput, Some("KLE functional editor")))
    {
        return Err(format!(
            "KUC selection did not retain body focus: {:?}",
            session.accesskit_focus()
        ));
    }
    Ok(session)
}

pub(super) fn focused_system_clipboard_body(text: &str) -> Result<Session, String> {
    let mut session = Session::with_host(
        FunctionalEditorHost::with_document(text, false)
            .map_err(|error| error.to_string())?
            .with_system_clipboard(),
    )?;
    select_all(&mut session)?;
    Ok(session)
}

pub(super) fn send(session: &mut Session, event: Event) -> Result<Vec<TextSurfaceEvent>, String> {
    let before = session.forwarder.text_history.len();
    let result = session.frame(input(vec![event]), |_| {});
    let events: Vec<_> = session
        .forwarder
        .text_history
        .iter()
        .skip(before)
        .cloned()
        .collect();
    result.map_err(|error| {
        format!("required body input failed: {error}; actual typed text events={events:?}")
    })?;
    Ok(events)
}

pub(super) fn preedit(text: &str) -> Event {
    Event::Ime(ImeEvent::Preedit {
        text: text.to_owned(),
        active_range_chars: None,
    })
}

pub(super) fn assert_unchanged(session: &Session) -> Result<(), String> {
    assert_document(session, ORIGINAL, (0, 4), 1, (0, 0), false)
}

pub(super) fn assert_committed(
    session: &mut Session,
    events: &[TextSurfaceEvent],
) -> Result<(), String> {
    assert_document(session, INSERTED, (15, 15), 2, (1, 0), true)?;
    assert_final_mutation(events)?;
    session.assert_accesskit_text(INSERTED)
}

pub(super) fn assert_clipboard_request(
    events: &[TextSurfaceEvent],
    operation: TextSurfaceClipboardOperation,
    start: usize,
    end: usize,
) -> Result<(), String> {
    let requests = events
        .iter()
        .filter_map(|event| match event {
            TextSurfaceEvent::ClipboardRequested {
                operation,
                selection_start,
                selection_end,
            } => Some((*operation, *selection_start, *selection_end)),
            _ => None,
        })
        .collect::<Vec<_>>();
    if requests != [(operation, start, end)] {
        return Err(format!(
            "expected exactly one {operation:?} request for {start}..{end}: actual={requests:?}, events={events:?}"
        ));
    }
    Ok(())
}

pub(super) fn assert_pasted(
    session: &mut Session,
    events: &[TextSurfaceEvent],
) -> Result<(), String> {
    assert_clipboard_request(events, TextSurfaceClipboardOperation::Paste, 0, 4)?;
    assert_document(session, INSERTED, (15, 15), 2, (1, 0), true)?;
    session.assert_accesskit_text(INSERTED)
}

pub(super) fn assert_preedit(events: &[TextSurfaceEvent]) -> Result<(), String> {
    let observed = events.iter().any(|event| {
        matches!(
            event,
            TextSurfaceEvent::TextArea(TextAreaEvent::ImeComposition(_))
        )
    });
    assert_lifecycle_without_change(events, observed, "ImeComposition")
}

pub(super) fn assert_cancel(events: &[TextSurfaceEvent]) -> Result<(), String> {
    let observed = events
        .iter()
        .any(|event| matches!(event, TextSurfaceEvent::CompositionCancelled));
    assert_lifecycle_without_change(events, observed, "CompositionCancelled")
}

pub(super) fn assert_ime_commit(events: &[TextSurfaceEvent]) -> Result<(), String> {
    let commit = events.iter().position(|event| {
        matches!(event,
        TextSurfaceEvent::TextArea(TextAreaEvent::ImeCommit(value)) if value == INSERTED)
    });
    let change = final_change(events).map(|(index, _)| index);
    if !matches!((commit, change), (Some(commit), Some(change)) if commit < change) {
        return Err(format!(
            "IME commit did not precede authoritative Change: {events:?}"
        ));
    }
    Ok(())
}

fn assert_lifecycle_without_change(
    events: &[TextSurfaceEvent],
    observed: bool,
    expected: &str,
) -> Result<(), String> {
    if !observed || final_change(events).is_some() {
        return Err(format!(
            "{expected} lifecycle emitted no notification or mutated text: {events:?}"
        ));
    }
    Ok(())
}

fn assert_final_mutation(events: &[TextSurfaceEvent]) -> Result<(), String> {
    let change = final_change(events);
    let selection = final_selection(events);
    if !matches!((change, selection), (Some((change, INSERTED)), Some((selection, 15, 15))) if selection > change)
    {
        return Err(format!(
            "body mutation omitted authoritative Change then final byte selection 15..15: {events:?}"
        ));
    }
    Ok(())
}

fn final_change(events: &[TextSurfaceEvent]) -> Option<(usize, &str)> {
    events
        .iter()
        .enumerate()
        .rev()
        .find_map(|(index, event)| match event {
            TextSurfaceEvent::TextArea(TextAreaEvent::Change(value)) => {
                Some((index, value.as_str()))
            }
            _ => None,
        })
}

fn final_selection(events: &[TextSurfaceEvent]) -> Option<(usize, usize, usize)> {
    events
        .iter()
        .enumerate()
        .rev()
        .find_map(|(index, event)| match event {
            TextSurfaceEvent::SelectionChanged {
                selection_start,
                selection_end,
            } => Some((index, *selection_start, *selection_end)),
            _ => None,
        })
}
