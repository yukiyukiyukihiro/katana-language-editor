use crate::host::HostError;
use katana_language_editor::editing::{ByteSelection, DocumentSnapshot};
use katana_ui_core::{atom::TextAreaEvent, text_surface::TextSurfaceEvent};
use std::sync::Arc;

mod frame_observation;
mod host;
mod observed_owner;
pub(crate) mod ordered;
mod preview;
mod scheduling;
pub(crate) mod standalone;

#[derive(Debug, Clone)]
enum InputBody {
    Presented(DocumentSnapshot),
    Changed {
        text: Arc<str>,
        selection: ByteSelection,
    },
}

/// KUCの通知から保持した入力面の本文。host command後の文書状態とは区別する。
#[derive(Debug, Clone)]
pub struct HistoryInputDocument {
    body: InputBody,
}

impl HistoryInputDocument {
    pub(crate) fn presented(snapshot: DocumentSnapshot) -> Self {
        Self {
            body: InputBody::Presented(snapshot),
        }
    }

    pub fn text(&self) -> &str {
        match &self.body {
            InputBody::Presented(snapshot) => snapshot.text(),
            InputBody::Changed { text, .. } => text,
        }
    }

    pub fn selection(&self) -> ByteSelection {
        match &self.body {
            InputBody::Presented(snapshot) => snapshot.selection(),
            InputBody::Changed { selection, .. } => *selection,
        }
    }

    pub(crate) fn observe(&self, events: &[TextSurfaceEvent]) -> Result<Self, HostError> {
        let (text, selection) = input_values(events, self.selection())?;
        match text {
            Some(value) => Ok(Self {
                body: InputBody::Changed {
                    selection: selection.validate(value)?,
                    text: Arc::from(value),
                },
            }),
            None => self.with_selection(selection),
        }
    }

    fn with_selection(&self, selection: ByteSelection) -> Result<Self, HostError> {
        let body = match &self.body {
            InputBody::Presented(snapshot) => {
                InputBody::Presented(snapshot.with_selection(selection)?)
            }
            InputBody::Changed { text, .. } => InputBody::Changed {
                selection: selection.validate(text)?,
                text: Arc::clone(text),
            },
        };
        Ok(Self { body })
    }
}

fn input_values(
    events: &[TextSurfaceEvent],
    initial: ByteSelection,
) -> Result<(Option<&str>, ByteSelection), HostError> {
    let mut text = None;
    let mut selection = Some(initial);
    for event in events {
        match event {
            TextSurfaceEvent::TextArea(TextAreaEvent::Change(value)) => {
                text = Some(value.as_str());
                selection = None;
            }
            TextSurfaceEvent::SelectionChanged {
                selection_start,
                selection_end,
            } => {
                selection = Some(ByteSelection::new(*selection_start, *selection_end));
            }
            _ => {}
        }
    }
    Ok((text, selection.ok_or(HostError::MissingFinalSelection)?))
}

#[cfg(test)]
mod tests;

pub(crate) use frame_observation::HistoryObservation;
pub(crate) use observed_owner::HistoryObservationFeeder;
pub use preview::PreparedHistoryPreview;
pub(crate) use preview::{HistoryRestoreInput, PreparedHistoryCandidate};
