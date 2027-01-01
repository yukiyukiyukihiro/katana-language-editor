use super::{
    DocumentOpenContext, DocumentSelectionError, DocumentSelectionOutcome, DocumentSelectionReport,
    TextAccessPolicy, report,
};
use crate::text_document_registry::direct_selection::{
    RegisteredContent, RequestedMaterializeError,
};
use crate::{Activation, WorkspaceNavigationCoordinator, WorkspaceUnsupportedKind};
use std::path::Path;

mod direct_admission;

impl WorkspaceNavigationCoordinator {
    pub(super) fn foreground_document(
        &mut self,
        path: &Path,
        context: &mut DocumentOpenContext<'_>,
    ) -> DocumentSelectionReport {
        let changed = self.active_path() != Some(path);
        match self.registry.first_registered(path) {
            Some(view) => {
                self.foreground_registered(path, view.slot, view.content, changed, context.policy)
            }
            None => self.foreground_new(path, changed, context),
        }
    }

    fn foreground_registered(
        &mut self,
        path: &Path,
        slot: usize,
        content: RegisteredContent,
        changed: bool,
        policy: TextAccessPolicy,
    ) -> DocumentSelectionReport {
        if let Err(error) =
            self.owner_registry_step(|registry| registry.select_registered_slot(slot))
        {
            return DocumentSelectionReport::new(DocumentSelectionOutcome::InternalFailure(
                error.into(),
            ));
        }
        if changed {
            self.scroll_to_line = None;
        }
        let outcome = match content {
            RegisteredContent::Unloaded => self.load_registered_document(path, slot, policy),
            RegisteredContent::Text => DocumentSelectionOutcome::ReusedText,
        };
        let mut report = DocumentSelectionReport::new(outcome);
        report.foreground_effects(false, changed);
        report
    }

    fn load_registered_document(
        &mut self,
        path: &Path,
        slot: usize,
        policy: TextAccessPolicy,
    ) -> DocumentSelectionOutcome {
        match direct_admission::unsupported_kind(path) {
            Some(WorkspaceUnsupportedKind::VirtualPath) => {
                return DocumentSelectionOutcome::RetainedVirtualUnloaded;
            }
            Some(kind) => return DocumentSelectionOutcome::Unsupported(kind),
            None => (),
        }
        match self.owner_registry_step(|registry| {
            registry.materialize_requested_text(slot, path, policy.read_only)
        }) {
            Ok(()) => DocumentSelectionOutcome::ReusedText,
            Err(RequestedMaterializeError::Host(source)) => {
                DocumentSelectionOutcome::RetainedUnloaded(DocumentSelectionError::Host {
                    requested_path: path.to_owned(),
                    source,
                })
            }
            Err(error) => {
                DocumentSelectionOutcome::InternalFailure(report::materialize_error(error, path))
            }
        }
    }

    fn foreground_new(
        &mut self,
        path: &Path,
        changed: bool,
        context: &mut DocumentOpenContext<'_>,
    ) -> DocumentSelectionReport {
        if let Some(kind) = direct_admission::unsupported_kind(path) {
            return DocumentSelectionReport::new(DocumentSelectionOutcome::Unsupported(kind));
        }
        if let Err(outcome) = self.load_new_document(path, context.policy) {
            return DocumentSelectionReport::new_failure(outcome);
        }
        if changed {
            self.scroll_to_line = None;
        }
        let mut report = DocumentSelectionReport::new(DocumentSelectionOutcome::OpenedText);
        report.foreground_effects(true, changed);
        self.save_document_append(context, &mut report);
        report
    }

    fn load_new_document(
        &mut self,
        path: &Path,
        policy: TextAccessPolicy,
    ) -> Result<(), DocumentSelectionOutcome> {
        match self.owner_registry_step(|registry| registry.activate_text(path, policy.read_only)) {
            Ok(Activation::Opened) => Ok(()),
            Ok(activation) => Err(DocumentSelectionOutcome::InternalFailure(
                DocumentSelectionError::UnexpectedActivation { activation },
            )),
            Err(source) => Err(DocumentSelectionOutcome::ForegroundLoadFailed(
                DocumentSelectionError::Host {
                    requested_path: path.to_owned(),
                    source,
                },
            )),
        }
    }
}
