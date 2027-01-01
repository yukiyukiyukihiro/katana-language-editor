use crate::{FunctionalEditorHost, event_batch::EventBatch, projection::LeaseFactory};
use katana_ui_core::{
    atom::TextAreaEvent, molecule::command_chrome::CommandChromeToolbarEvent,
    text_surface::TextSurfaceEvent,
};
use std::{error::Error, fs};

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

#[test]
fn save_notice_policy_reads_state_when_the_effect_is_consumed() -> TestResult {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("document.md");
    fs::write(&path, "before")?;
    let host = FunctionalEditorHost::with_file(&path, false)?;
    consume(&host, edit("after"))?;
    *host.effect_error_slot().borrow_mut() = Some("existing notice".into());

    let first_save = effect(&host, save());
    let second_save = effect(&host, save());
    first_save
        .consume_once()
        .map_err(|error| format!("{error:?}"))?;
    *host.effect_error_slot().borrow_mut() = Some("existing notice".into());
    second_save
        .consume_once()
        .map_err(|error| format!("{error:?}"))?;

    assert!(!host.state().dirty);
    assert_eq!(host.state().text, "after");
    assert_eq!(fs::read_to_string(path)?, "after");
    assert_eq!(host.last_effect_error().as_deref(), Some("existing notice"));
    Ok(())
}

fn consume(host: &FunctionalEditorHost, batch: EventBatch) -> TestResult {
    effect(host, batch)
        .consume_once()
        .map_err(|error| format!("{error:?}"))?;
    Ok(())
}

fn effect(
    host: &FunctionalEditorHost,
    batch: EventBatch,
) -> katana_ui_core::egui::text_command_surface::KucOpaqueHostEffectBatch {
    let shared = host.shared();
    let state = shared.borrow();
    LeaseFactory::batch_effect(
        shared.clone(),
        host.effect_error_slot(),
        state.snapshot.revision(),
        state.latest_projection_revision,
        batch,
    )
}

fn save() -> EventBatch {
    EventBatch {
        text: Vec::new(),
        toolbar: vec![CommandChromeToolbarEvent::CommandActivated {
            action_id: "save".into(),
        }],
        search: Vec::new(),
    }
}

fn edit(text: &str) -> EventBatch {
    EventBatch {
        text: vec![
            TextSurfaceEvent::TextArea(TextAreaEvent::Change(text.into())),
            TextSurfaceEvent::SelectionChanged {
                selection_start: text.len(),
                selection_end: text.len(),
            },
        ],
        toolbar: Vec::new(),
        search: Vec::new(),
    }
}
