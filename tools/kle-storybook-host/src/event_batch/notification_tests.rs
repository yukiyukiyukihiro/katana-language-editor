use super::{
    EventBatch, TextAreaEvent, TextSurfaceEvent, TextSurfaceHistoryOperation, batch,
    toolbar_history,
};

const NON_NOTIFICATION_CASE_COUNT: usize = 7;

pub(super) fn assert_exact_and_nonempty() {
    let notification = TextSurfaceEvent::FocusChanged(true);
    assert!(
        batch(vec![notification.clone()], Vec::new(), Vec::new())
            .is_notification_only_history_observation()
    );
    let cases = negative_cases(notification);
    assert!(
        cases
            .iter()
            .all(|batch| !batch.is_notification_only_history_observation())
    );
}

fn negative_cases(notification: TextSurfaceEvent) -> [EventBatch; NON_NOTIFICATION_CASE_COUNT] {
    [
        batch(Vec::new(), Vec::new(), Vec::new()),
        text_batch(TextSurfaceEvent::SelectionChanged {
            selection_start: 0,
            selection_end: 0,
        }),
        text_batch(TextSurfaceEvent::TextArea(TextAreaEvent::Change(
            "edit".into(),
        ))),
        text_batch(TextSurfaceEvent::HistoryRequested(
            TextSurfaceHistoryOperation::Undo,
        )),
        clipboard_batch(),
        batch(
            vec![notification],
            vec![toolbar_history("undo")],
            Vec::new(),
        ),
        search_batch(),
    ]
}

fn text_batch(event: TextSurfaceEvent) -> EventBatch {
    batch(vec![event], Vec::new(), Vec::new())
}

fn clipboard_batch() -> EventBatch {
    text_batch(TextSurfaceEvent::ClipboardRequested {
        operation: katana_ui_core::text_surface::TextSurfaceClipboardOperation::Paste,
        selection_start: 0,
        selection_end: 0,
    })
}

fn search_batch() -> EventBatch {
    batch(
        vec![TextSurfaceEvent::FocusChanged(true)],
        Vec::new(),
        vec![
            katana_ui_core::molecule::command_chrome::CommandChromeSearchEvent::Strip {
                event: katana_ui_core::molecule::structured::SearchControlStripEvent::SearchNavigationRequested {
                    direction: katana_ui_core::molecule::structured::SearchNavigationDirection::Next,
                },
            },
        ],
    )
}
