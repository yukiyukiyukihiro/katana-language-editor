use super::{FunctionalEditorHost, HistoryRestoreExecutionError, HostError, State};
use crate::{
    LeaseProvider,
    history_input::{HistoryRestoreInput, PreparedHistoryCandidate},
    host_history::HistoryBinding,
    projection::LeaseFactory,
    workspace_owner::projection::WorkspaceEffectScope,
};
use katana_language_editor::HostProjectionProvider;
use katana_language_editor_egui::EguiTextCommandSurfaceEditor;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionLease as ProjectionLease, KucUiSelectionSnapshot,
};
use std::rc::Rc;

mod preconditions;
use preconditions::{genuine_before, next_projection_revision, validate_input};

impl FunctionalEditorHost {
    /// 観測済み単一履歴を確定する。Workspaceのowner/scope認可は呼出し側で保持する。
    /// Context全体の完了後に呼び、描画pass内では使用しない。
    pub fn restore_history_with_ui(
        &self,
        redo: bool,
        binding: HistoryBinding,
        editor: &mut EguiTextCommandSurfaceEditor<LeaseProvider>,
    ) -> Result<(), HistoryRestoreExecutionError> {
        self.restore_history_with_composition(
            HistoryRestoreInput::Isolated { redo },
            binding,
            editor,
            |state, revision| {
                self.restore_lease(state, revision, None)
                    .map_err(Into::into)
            },
        )
    }

    /// Workspaceは所有中のchild leaseを合成する。任意callbackを公開APIにしない。
    pub(crate) fn restore_history_with_composition<Provider, Composer>(
        &self,
        input: HistoryRestoreInput,
        binding: HistoryBinding,
        editor: &mut EguiTextCommandSurfaceEditor<Provider>,
        compose: Composer,
    ) -> Result<(), HistoryRestoreExecutionError>
    where
        Provider: HostProjectionProvider<Lease = ProjectionLease>,
        Composer: FnMut(&State, u64) -> Result<ProjectionLease, HistoryRestoreExecutionError>,
    {
        let mut state = self
            .state
            .try_borrow_mut()
            .map_err(|_| HostError::StateBorrowConflict)?;
        validate_input(self.document_identity, &state, binding, &input)?;
        let before = match &input {
            HistoryRestoreInput::Ordered(_) => {
                return Err(HostError::InvalidHistoryObservation.into());
            }
            HistoryRestoreInput::Isolated { .. } => genuine_before(editor)?,
            HistoryRestoreInput::BoundIsolated { observation, .. } => {
                observation.isolated_before()?
            }
            HistoryRestoreInput::TerminalUndo { observation, .. } => observation.snapshots()?.0,
        };
        let prepared = PreparedHistoryCandidate::prepare_restore(&state, input)?;
        self.execute_prepared(&mut state, editor, prepared, before, compose)
    }

    fn execute_prepared<Provider, Composer>(
        &self,
        state: &mut State,
        editor: &mut EguiTextCommandSurfaceEditor<Provider>,
        prepared: PreparedHistoryCandidate,
        before: KucUiSelectionSnapshot,
        mut compose: Composer,
    ) -> Result<(), HistoryRestoreExecutionError>
    where
        Provider: HostProjectionProvider<Lease = ProjectionLease>,
        Composer: FnMut(&State, u64) -> Result<ProjectionLease, HistoryRestoreExecutionError>,
    {
        let revision = next_projection_revision(state)?;
        let lease = compose(prepared.candidate(), revision)?;
        state.latest_projection_revision = revision;
        match Self::restore_candidate(state, editor, prepared, lease, revision) {
            Ok(()) => Ok(()),
            Err(source) => self.rollback_or_report(state, editor, before, source, compose),
        }
    }

    fn restore_candidate<Provider>(
        state: &mut State,
        editor: &mut EguiTextCommandSurfaceEditor<Provider>,
        mut prepared: PreparedHistoryCandidate,
        lease: ProjectionLease,
        reserved_projection: u64,
    ) -> Result<(), HistoryRestoreExecutionError>
    where
        Provider: HostProjectionProvider<Lease = ProjectionLease>,
    {
        let request = Rc::new(prepared.target_snapshot().restore_request());
        let receipt = editor
            .prepare_ui_selection_restore_with_lease(lease)?
            .restore_owned_once(Rc::clone(&request))?;
        if !receipt.matches_request(&request) {
            return Err(HistoryRestoreExecutionError::ReceiptMismatch);
        }
        prepared.complete_ui_restore();
        let (mut candidate, _, journal_commit) = prepared.into_parts();
        candidate.latest_projection_revision = reserved_projection;
        *state = candidate;
        journal_commit.commit();
        drop(receipt);
        Ok(())
    }

    fn rollback_or_report<Provider, Composer>(
        &self,
        state: &mut State,
        editor: &mut EguiTextCommandSurfaceEditor<Provider>,
        before: KucUiSelectionSnapshot,
        source: HistoryRestoreExecutionError,
        mut compose: Composer,
    ) -> Result<(), HistoryRestoreExecutionError>
    where
        Provider: HostProjectionProvider<Lease = ProjectionLease>,
        Composer: FnMut(&State, u64) -> Result<ProjectionLease, HistoryRestoreExecutionError>,
    {
        match self.restore_before(state, editor, before, &mut compose) {
            Ok(()) => Err(source),
            Err(rollback) => Err(HistoryRestoreExecutionError::TerminalRollback {
                source: Box::new(source),
                rollback: Box::new(rollback),
            }),
        }
    }

    fn restore_before<Provider, Composer>(
        &self,
        state: &mut State,
        editor: &mut EguiTextCommandSurfaceEditor<Provider>,
        before: KucUiSelectionSnapshot,
        compose: &mut Composer,
    ) -> Result<(), HistoryRestoreExecutionError>
    where
        Provider: HostProjectionProvider<Lease = ProjectionLease>,
        Composer: FnMut(&State, u64) -> Result<ProjectionLease, HistoryRestoreExecutionError>,
    {
        let revision = next_projection_revision(state)?;
        let lease = compose(state, revision)?;
        state.latest_projection_revision = revision;
        let request = Rc::new(before.restore_request());
        let receipt = editor
            .prepare_ui_selection_restore_with_lease(lease)?
            .restore_owned_once(Rc::clone(&request))?;
        receipt
            .matches_request(&request)
            .then_some(())
            .ok_or(HistoryRestoreExecutionError::ReceiptMismatch)
    }

    pub(crate) fn restore_lease(
        &self,
        candidate: &State,
        reserved_projection: u64,
        scope: Option<WorkspaceEffectScope>,
    ) -> Result<ProjectionLease, HostError> {
        LeaseFactory::new(self).issue_history_restore(candidate, reserved_projection, scope)
    }
}
