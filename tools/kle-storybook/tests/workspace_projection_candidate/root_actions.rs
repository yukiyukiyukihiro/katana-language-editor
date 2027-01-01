use super::{
    TestResult,
    root::{RootSession, input},
};
use egui::{Event, Key, Modifiers};
use katana_ui_core::egui::text_command_surface::{
    KucInteractionActionClass, KucInteractionSelector, KucOpaqueClickContinuation,
};

const CLICK_FRAME_LIMIT: usize = 5;

pub(super) fn save(root: &mut RootSession) -> TestResult {
    for pressed in [true, false] {
        root.send(vec![Event::Key {
            key: Key::F10,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers {
                shift: true,
                ..Default::default()
            },
        }])?;
    }
    let frame = root.queue(Vec::new())?;
    root.delivery.consume()?;
    let selector = KucInteractionSelector::new("save", KucInteractionActionClass::ContextMenuItem);
    let mut next = Some(frame.interaction_locator().begin_click(selector)?);
    for _ in 0..CLICK_FRAME_LIMIT {
        let Some(current) = next.take() else {
            return Ok(());
        };
        next = advance(root, current)?;
    }
    if next.is_some() {
        return Err("save click continuation exhausted".into());
    }
    Ok(())
}

fn advance(
    root: &mut RootSession,
    mut current: KucOpaqueClickContinuation,
) -> TestResult<Option<KucOpaqueClickContinuation>> {
    let mut raw = input(Vec::new());
    current.apply_to_raw_input_once(&mut raw)?;
    let frame = root.render(raw)?;
    frame
        .forward_events_once(&mut root.delivery)
        .map_err(|error| format!("{error:?}"))?;
    root.delivery.consume()?;
    Ok(current.advance(frame.interaction_locator())?)
}
