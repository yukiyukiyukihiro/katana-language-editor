use super::{HistoryBinding, HistoryTransitionError, HostHistory, ObservedDocumentHistory};
use crate::host::HostError;
use katana_language_editor::editing::{DocumentSnapshot, EditTransaction};
use katana_ui_core::egui::text_command_surface::KucUiSelectionSnapshot;

#[derive(Clone, Debug)]
pub(crate) enum HistoryOwner {
    Direct(Box<HostHistory>),
    Observed(Box<ObservedDocumentHistory>),
}

impl Default for HistoryOwner {
    fn default() -> Self {
        Self::Direct(Box::new(HostHistory::new()))
    }
}

impl HistoryOwner {
    pub(crate) fn next_stable_observation_time(
        &self,
        live: &DocumentSnapshot,
        binding: HistoryBinding,
    ) -> Result<Option<f64>, HostError> {
        match self {
            Self::Direct(_) => Ok(None),
            Self::Observed(history) => history
                .next_stable_observation_time(live, binding)
                .map_err(Self::map_error),
        }
    }

    pub(crate) fn undo_len(&self) -> usize {
        match self {
            Self::Direct(history) => history.undo_len(),
            Self::Observed(history) => history.counts().0,
        }
    }

    pub(crate) fn redo_len(&self) -> usize {
        match self {
            Self::Direct(history) => history.redo_len(),
            Self::Observed(history) => history.counts().1,
        }
    }

    pub(crate) fn apply(
        &mut self,
        live: &DocumentSnapshot,
        edit: EditTransaction,
    ) -> Result<DocumentSnapshot, HostError> {
        match self {
            Self::Direct(history) => history.apply(live, edit).map_err(Into::into),
            Self::Observed(history) => history
                .apply(live, history.binding(), edit)
                .map_err(Self::map_error),
        }
    }

    pub(crate) fn move_selection(&mut self, live: &DocumentSnapshot, result: &DocumentSnapshot) {
        if let Self::Observed(history) = self {
            history.move_selection(live, result);
        }
    }

    pub(crate) fn move_history(
        &mut self,
        live: &DocumentSnapshot,
        redo: bool,
    ) -> Result<(DocumentSnapshot, Option<KucUiSelectionSnapshot>), HostError> {
        match self {
            Self::Direct(history) => {
                let result = if redo {
                    history.redo(live)
                } else {
                    history.undo(live)
                }?;
                Ok((result, None))
            }
            Self::Observed(history) => {
                let binding = history.binding();
                let plan = if redo {
                    history.plan_redo(live, binding)
                } else {
                    history.plan_undo(live, binding)
                }
                .map_err(Self::map_error)?;
                let (candidate, _, result, ui) = plan.into_parts();
                **history = candidate;
                Ok((result, ui))
            }
        }
    }

    pub(crate) fn observed(
        &mut self,
        live: &DocumentSnapshot,
        binding: HistoryBinding,
        ui: KucUiSelectionSnapshot,
    ) -> Result<&mut ObservedDocumentHistory, HostError> {
        match self {
            Self::Observed(history) => Ok(history),
            Self::Direct(direct) => {
                let direct = std::mem::take(direct);
                match ObservedDocumentHistory::from_direct(*direct, live, binding, ui.clone()) {
                    Ok(history) => *self = Self::Observed(Box::new(history)),
                    Err(failure) => {
                        let (error, direct) = failure.into_parts();
                        *self = Self::Direct(direct);
                        return Err(Self::map_error(error));
                    }
                }
                self.observed(live, binding, ui)
            }
        }
    }
    pub(crate) fn map_error(error: HistoryTransitionError) -> HostError {
        match error {
            HistoryTransitionError::Editing(error) => HostError::Editing(error),
            other => HostError::History(other),
        }
    }
}

#[cfg(test)]
mod tests;
