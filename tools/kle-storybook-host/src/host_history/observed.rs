use katana_language_editor::editing::{
    ByteSelection, DocumentSnapshot, EditingError, EditingTimeline, HistoryTimeError,
};
use katana_ui_core::egui::text_command_surface::KucUiSelectionSnapshot;
use uuid::Uuid;

use super::HostHistory;

mod migration;
mod moves;
mod observation;
mod scheduling;
pub use migration::MigrationFailure;
pub use moves::HistoryMovePlan;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HistoryBinding {
    pub document: Uuid,
    pub root: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum HistoryTransitionError {
    #[error(transparent)]
    Editing(#[from] EditingError),
    #[error(transparent)]
    Time(#[from] HistoryTimeError),
    #[error("history belongs to another document or root")]
    BindingMismatch,
    #[error("the live document has no matching committed observation")]
    MissingObservation,
    #[error("the target document selection differs from its observed UI state")]
    ObservedTargetMismatch,
    #[error("history point identity overflow")]
    IdentityOverflow,
}

#[derive(Debug, Clone)]
struct Body {
    source: crate::HistoryInputDocument,
}

impl Body {
    fn from_snapshot(value: &DocumentSnapshot) -> Self {
        Self {
            source: crate::HistoryInputDocument::presented(value.clone()),
        }
    }

    fn from_input(value: &crate::HistoryInputDocument) -> Self {
        Self {
            source: value.clone(),
        }
    }

    fn text(&self) -> &str {
        self.source.text()
    }

    fn selection(&self) -> ByteSelection {
        self.source.selection()
    }

    fn matches(&self, value: &DocumentSnapshot) -> bool {
        self.text() == value.text() && self.selection() == value.selection()
    }

    fn has_same_text(&self, other: &Self) -> bool {
        self.text() == other.text()
    }
}

impl PartialEq for Body {
    fn eq(&self, other: &Self) -> bool {
        self.text() == other.text() && self.selection() == other.selection()
    }
}
impl Eq for Body {}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Proof {
    Direct,
    Observed(KucUiSelectionSnapshot),
    Unobserved,
}

#[derive(Debug, Clone)]
struct Point {
    body: Body,
    proof: Proof,
    arrival_before: Option<Body>,
    identity: u64,
}

impl PartialEq for Point {
    fn eq(&self, other: &Self) -> bool {
        self.body == other.body && self.proof == other.proof
    }
}
impl Eq for Point {}

#[derive(Debug, Clone)]
pub struct ObservedDocumentHistory {
    timeline: EditingTimeline<Point>,
    current: Option<Point>,
    pending: Option<Body>,
    expected_revision: u64,
    binding: HistoryBinding,
    next_identity: u64,
}

impl ObservedDocumentHistory {
    fn replace_point(&mut self, replacement: &Point) {
        let timeline = std::mem::take(&mut self.timeline);
        self.timeline = timeline.map_states(|point| {
            if point.identity == replacement.identity {
                replacement.clone()
            } else {
                point
            }
        });
    }

    fn validate(
        &self,
        live: &DocumentSnapshot,
        binding: HistoryBinding,
    ) -> Result<(), HistoryTransitionError> {
        if self.binding != binding {
            return Err(HistoryTransitionError::BindingMismatch);
        }
        if live.is_read_only() {
            return Err(EditingError::ReadOnly.into());
        }
        if live.revision() != self.expected_revision {
            return Err(EditingError::StaleRevision {
                expected: self.expected_revision,
                actual: live.revision(),
            }
            .into());
        }
        let body = self
            .pending
            .as_ref()
            .or_else(|| self.current.as_ref().map(|p| &p.body));
        if body.is_some_and(|body| body.text() != live.text()) {
            return Err(EditingError::PreimageMismatch.into());
        }
        Ok(())
    }

    fn allocate(&mut self) -> Result<u64, HistoryTransitionError> {
        let id = self.next_identity;
        self.next_identity = id
            .checked_add(1)
            .ok_or(HistoryTransitionError::IdentityOverflow)?;
        Ok(id)
    }

    fn checked_current(&self, live: &DocumentSnapshot) -> Result<&Point, HistoryTransitionError> {
        if self.pending.is_some() {
            return Err(HistoryTransitionError::MissingObservation);
        }
        let current = self
            .current
            .as_ref()
            .ok_or(HistoryTransitionError::MissingObservation)?;
        if !current.body.matches(live) {
            return Err(HistoryTransitionError::MissingObservation);
        }
        Ok(current)
    }

    pub fn undo_len(
        &self,
        live: &DocumentSnapshot,
        binding: HistoryBinding,
    ) -> Result<usize, HistoryTransitionError> {
        self.validate(live, binding)?;
        Ok(self.timeline.undo_len(self.checked_current(live)?))
    }

    pub fn redo_len(
        &self,
        live: &DocumentSnapshot,
        binding: HistoryBinding,
    ) -> Result<usize, HistoryTransitionError> {
        self.validate(live, binding)?;
        Ok(self.timeline.redo_len(self.checked_current(live)?))
    }
}

#[cfg(test)]
mod body_tests;
