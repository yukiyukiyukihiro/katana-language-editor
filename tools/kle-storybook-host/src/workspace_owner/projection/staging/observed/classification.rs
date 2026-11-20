use super::super::PendingInput;
use crate::event_batch::EventBatch;
use katana_ui_core::text_surface::TextSurfaceEvent;

pub(super) fn is_selection_only_batch(batch: &EventBatch) -> bool {
    !batch.text.is_empty()
        && batch.permits_history_observation()
        && batch
            .text
            .iter()
            .any(|event| matches!(event, TextSurfaceEvent::SelectionChanged { .. }))
        && !batch.text.iter().any(|event| {
            matches!(
                event,
                TextSurfaceEvent::TextArea(katana_ui_core::atom::TextAreaEvent::Change(_))
            )
        })
}

pub(super) fn is_notification_only_input(input: Option<&PendingInput>) -> bool {
    matches!(input, Some(PendingInput::Document(batch)) if batch.is_notification_only_history_observation())
}

#[cfg(test)]
mod tests {
    use super::super::super::PendingInput;
    use super::{is_notification_only_input, is_selection_only_batch};
    use crate::event_batch::EventBatch;
    use katana_ui_core::{
        atom::TextAreaEvent,
        molecule::command_chrome::CommandChromeToolbarEvent,
        text_surface::{TextSurfaceEvent, TextSurfaceHistoryOperation},
    };

    fn batch(text: Vec<TextSurfaceEvent>) -> EventBatch {
        EventBatch {
            text,
            toolbar: Vec::new(),
            search: Vec::new(),
        }
    }

    #[test]
    fn selection_only_batch_excludes_document_changes_and_commands() {
        assert!(is_selection_only_batch(&batch(vec![
            TextSurfaceEvent::FocusChanged(true),
            TextSurfaceEvent::SelectionChanged {
                selection_start: 1,
                selection_end: 1,
            },
        ])));

        let cases = rejected_selection_batches();
        assert!(cases.iter().all(|batch| !is_selection_only_batch(batch)));
    }

    fn rejected_selection_batches() -> [EventBatch; 6] {
        [
            batch(Vec::new()),
            batch(vec![TextSurfaceEvent::TextArea(TextAreaEvent::Change(
                "changed".into(),
            ))]),
            batch(vec![TextSurfaceEvent::HistoryRequested(
                TextSurfaceHistoryOperation::Undo,
            )]),
            batch(vec![TextSurfaceEvent::ClipboardRequested {
                operation: katana_ui_core::text_surface::TextSurfaceClipboardOperation::Paste,
                selection_start: 1,
                selection_end: 1,
            }]),
            toolbar_batch(),
            search_batch(),
        ]
    }

    fn toolbar_batch() -> EventBatch {
        let mut toolbar = batch(vec![TextSurfaceEvent::SelectionChanged {
            selection_start: 1,
            selection_end: 1,
        }]);
        toolbar
            .toolbar
            .push(CommandChromeToolbarEvent::CommandActivated {
                action_id: "undo".into(),
            });
        toolbar
    }

    fn search_batch() -> EventBatch {
        let mut search = batch(vec![TextSurfaceEvent::SelectionChanged {
            selection_start: 1,
            selection_end: 1,
        }]);
        search.search.push(
            katana_ui_core::molecule::command_chrome::CommandChromeSearchEvent::Strip {
                event: katana_ui_core::molecule::structured::SearchControlStripEvent::SearchNavigationRequested {
                    direction: katana_ui_core::molecule::structured::SearchNavigationDirection::Next,
                },
            },
        );
        search
    }

    #[test]
    fn notification_only_input_excludes_combined_effects() {
        let input = PendingInput::Combined(
            batch(vec![TextSurfaceEvent::FocusChanged(true)]),
            Vec::new(),
        );
        assert!(!is_notification_only_input(Some(&input)));
    }
}
