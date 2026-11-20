use super::queue::Disposition;
use crate::{
    FunctionalEditorHost, HistoryRestoreExecutionError as Error, HostError, LeaseProvider,
    history_input::{HistoryRestoreInput, PreparedHistoryCandidate},
    host::State,
};
use katana_language_editor_egui::ForwardedInput;
use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease as Lease;
use std::rc::Rc;

#[cfg(test)]
mod tests;

pub(super) fn execute(
    host: &FunctionalEditorHost,
    state: &mut State,
    input: HistoryRestoreInput,
    port: &mut ForwardedInput<'_, LeaseProvider>,
    pending: &mut Disposition,
    clears_error: bool,
) -> Result<(), Error> {
    let (prepared, revision, lease) = prepare(host, state, input)?;
    let errors = host.effect_error_slot();
    let mut notice = errors
        .try_borrow_mut()
        .map_err(|_| HostError::StateBorrowConflict)?;
    let result = commit(
        state,
        prepared,
        lease,
        revision,
        port,
        pending,
        clears_error.then_some(&mut *notice),
    );
    drop(notice);
    let failure = match result {
        Ok(()) => return Ok(()),
        Err(error) => error,
    };
    Err(rollback_error(failure, rollback(host, state, port)))
}

fn prepare(
    host: &FunctionalEditorHost,
    state: &mut State,
    input: HistoryRestoreInput,
) -> Result<(PreparedHistoryCandidate, u64, Lease), Error> {
    let prepared = PreparedHistoryCandidate::prepare_restore(state, input)?;
    let revision = next_revision(state)?;
    let lease = host.restore_lease(prepared.candidate(), revision, None)?;
    Ok((prepared, revision, lease))
}

fn commit(
    state: &mut State,
    mut prepared: PreparedHistoryCandidate,
    lease: Lease,
    revision: u64,
    port: &mut ForwardedInput<'_, LeaseProvider>,
    pending: &mut Disposition,
    clear_notice: Option<&mut Option<String>>,
) -> Result<(), Error> {
    let request = Rc::new(prepared.target_snapshot().restore_request());
    state.latest_projection_revision = revision;
    let receipt = port.restore_candidate(lease, Rc::clone(&request))?;
    if !receipt.matches_request(&request) {
        return Err(Error::ReceiptMismatch);
    }
    prepared.complete_ui_restore();
    let (mut candidate, _, journal) = prepared.into_parts();
    candidate.latest_projection_revision = revision;
    *state = candidate;
    journal.commit();
    pending.accept();
    if let Some(notice) = clear_notice {
        *notice = None;
    }
    drop(receipt);
    Ok(())
}

fn rollback(
    host: &FunctionalEditorHost,
    state: &mut State,
    port: &mut ForwardedInput<'_, LeaseProvider>,
) -> Result<(), Error> {
    let revision = next_revision(state)?;
    let lease = host.restore_lease(state, revision, None)?;
    state.latest_projection_revision = revision;
    let _receipt = port.restore_before(lease)?;
    Ok(())
}

fn rollback_error(source: Error, rollback: Result<(), Error>) -> Error {
    match rollback {
        Ok(()) => source,
        Err(rollback) => Error::TerminalRollback {
            source: Box::new(source),
            rollback: Box::new(rollback),
        },
    }
}

fn next_revision(state: &State) -> Result<u64, HostError> {
    state
        .latest_projection_revision
        .checked_add(1)
        .ok_or(HostError::RevisionOverflow)
}
