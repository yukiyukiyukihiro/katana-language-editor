use super::{
    Body, HistoryBinding, HistoryTransitionError, HostHistory, ObservedDocumentHistory, Point,
    Proof,
};
use katana_language_editor::editing::{DocumentSnapshot, EditingError};
use katana_ui_core::egui::text_command_surface::KucUiSelectionSnapshot;

#[derive(Debug, thiserror::Error)]
#[error("could not migrate direct document history: {error}")]
pub struct MigrationFailure {
    #[source]
    error: HistoryTransitionError,
    original: Box<HostHistory>,
}

impl MigrationFailure {
    pub fn error(&self) -> &HistoryTransitionError {
        &self.error
    }
    pub fn into_parts(self) -> (HistoryTransitionError, Box<HostHistory>) {
        (self.error, self.original)
    }
}

impl ObservedDocumentHistory {
    pub fn from_direct(
        direct: HostHistory,
        live: &DocumentSnapshot,
        binding: HistoryBinding,
        ui: KucUiSelectionSnapshot,
    ) -> Result<Self, MigrationFailure> {
        let (direct, next, after_empty) = prepare(direct, live)?;
        let current_id = direct.current.as_ref().map(|point| point.after.revision());
        let current = initial_current(&direct, live, &ui, next);
        let timeline = direct
            .timeline
            .map_states(|point| convert(&point, current_id, live, &ui));
        Ok(Self {
            timeline,
            current: Some(current),
            pending: None,
            expected_revision: live.revision(),
            binding,
            next_identity: after_empty,
        })
    }
}

fn initial_current(
    direct: &HostHistory,
    live: &DocumentSnapshot,
    ui: &KucUiSelectionSnapshot,
    next: u64,
) -> Point {
    match &direct.current {
        Some(point) => convert(point, Some(point.after.revision()), live, ui),
        None => Point {
            body: Body::from_snapshot(live),
            proof: Proof::Observed(ui.clone()),
            arrival_before: None,
            identity: next,
        },
    }
}

fn prepare(
    direct: HostHistory,
    live: &DocumentSnapshot,
) -> Result<(HostHistory, u64, u64), MigrationFailure> {
    let next = match validate_direct(&direct, live) {
        Ok(next) => next,
        Err(error) => {
            return Err(MigrationFailure {
                error,
                original: Box::new(direct),
            });
        }
    };
    let after_empty = if direct.current.is_none() {
        match next.checked_add(1) {
            Some(value) => value,
            None => {
                return Err(MigrationFailure {
                    error: HistoryTransitionError::IdentityOverflow,
                    original: Box::new(direct),
                });
            }
        }
    } else {
        next
    };
    Ok((direct, next, after_empty))
}

fn validate_direct(
    direct: &HostHistory,
    live: &DocumentSnapshot,
) -> Result<u64, HistoryTransitionError> {
    direct.check_revision(live)?;
    if live.is_read_only() {
        return Err(EditingError::ReadOnly.into());
    }
    if direct
        .current
        .as_ref()
        .is_some_and(|point| point.after.text() != live.text())
    {
        return Err(EditingError::PreimageMismatch.into());
    }
    let mut max = live.revision();
    let _ = direct.timeline.clone().map_states(|point| {
        max = max.max(point.after.revision());
    });
    max.checked_add(1)
        .ok_or(HistoryTransitionError::IdentityOverflow)
}

fn convert(
    point: &super::super::DirectPoint,
    current_id: Option<u64>,
    live: &DocumentSnapshot,
    ui: &KucUiSelectionSnapshot,
) -> Point {
    let is_current = current_id == Some(point.after.revision());
    Point {
        body: if is_current {
            Body::from_snapshot(live)
        } else {
            Body::from_snapshot(&point.after)
        },
        proof: if is_current {
            Proof::Observed(ui.clone())
        } else {
            Proof::Direct
        },
        arrival_before: Some(Body::from_snapshot(&point.before)),
        identity: point.after.revision(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use katana_language_editor::editing::{ByteSelection, EditTransaction};

    #[test]
    fn stale_migration_precheck_preserves_direct_history() -> Result<(), Box<dyn std::error::Error>>
    {
        let initial = DocumentSnapshot::new("a", ByteSelection::new(1, 1), 0, false)?;
        let mut direct = HostHistory::new();
        let edited = direct.apply(
            &initial,
            EditTransaction::new(&initial, "ab", ByteSelection::new(2, 2))?,
        )?;
        let failure = prepare(direct, &initial)
            .err()
            .ok_or("stale migration must fail")?;
        let (error, mut original) = failure.into_parts();
        assert!(matches!(
            error,
            HistoryTransitionError::Editing(EditingError::StaleRevision { .. })
        ));
        assert_eq!(original.undo(&edited)?.text(), "a");
        Ok(())
    }
}
