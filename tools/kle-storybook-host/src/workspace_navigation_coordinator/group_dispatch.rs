use super::{DocumentOpenContext, SelectionIntent, WorkspaceNavigationCoordinator};
use std::path::{Path, PathBuf};

#[path = "group_dispatch/types.rs"]
mod types;
pub use types::{
    DirectDocumentRestoreReport, GroupDocumentAddReport, GroupDocumentOpenContext,
    PendingDocumentOpenReport,
};

impl WorkspaceNavigationCoordinator {
    pub fn pending_document_opens(&self) -> impl Iterator<Item = &Path> {
        self.pending_document_loads.iter().map(PathBuf::as_path)
    }

    pub fn add_group_and_open(
        &mut self,
        id: &str,
        members: Vec<PathBuf>,
        context: GroupDocumentOpenContext<'_>,
    ) -> GroupDocumentAddReport {
        let to_open = context.groups.prepare_add(id, members, &mut self.registry);
        self.save_and_open_prepared_group(to_open, context)
    }

    pub(super) fn save_and_open_prepared_group(
        &mut self,
        to_open: Vec<PathBuf>,
        mut context: GroupDocumentOpenContext<'_>,
    ) -> GroupDocumentAddReport {
        let save_before_open = context.save(&self.registry);
        let first = to_open.first().map(|path| {
            self.select_document(path, SelectionIntent::Foreground, context.selection())
        });
        let enqueued: Vec<PathBuf> = to_open.iter().skip(1).cloned().collect();
        self.pending_document_loads.extend(enqueued.iter().cloned());
        GroupDocumentAddReport {
            to_open,
            save_before_open,
            first,
            enqueued,
        }
    }

    pub fn poll_pending_document_open(
        &mut self,
        mut context: GroupDocumentOpenContext<'_>,
    ) -> PendingDocumentOpenReport {
        let popped = self.pending_document_loads.pop_front();
        let selection = popped.as_ref().map(|path| {
            self.select_document(path, SelectionIntent::Background, context.selection())
        });
        PendingDocumentOpenReport {
            repaint_required: popped.is_some(),
            popped,
            selection,
        }
    }

    pub fn restore_closed_document(
        &mut self,
        mut context: GroupDocumentOpenContext<'_>,
    ) -> Option<DirectDocumentRestoreReport> {
        let (path, saved_pin) = self.registry.take_direct_restore()?;
        let selection =
            self.select_document(&path, SelectionIntent::Foreground, context.selection());
        self.owner_registry_step(|registry| registry.finish_direct_restore(&path, saved_pin));
        let final_save = context.save(&self.registry);
        Some(DirectDocumentRestoreReport {
            path,
            saved_pin,
            selection,
            final_save,
        })
    }
}

impl GroupDocumentOpenContext<'_> {
    fn selection(&mut self) -> DocumentOpenContext<'_> {
        DocumentOpenContext {
            groups: &*self.groups,
            store: self.store,
            documents: &mut *self.documents,
            workspace: &mut *self.workspace,
            settings_save_error: &mut *self.settings_save_error,
            policy: self.policy,
        }
    }

    fn save(
        &mut self,
        registry: &crate::TextDocumentRegistry,
    ) -> Result<crate::WorkspaceSaveReport, crate::DocumentAdmissionError> {
        self.store.save(
            registry,
            self.groups,
            self.documents,
            self.workspace,
            self.settings_save_error,
        )
    }
}
