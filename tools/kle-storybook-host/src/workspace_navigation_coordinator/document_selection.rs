use super::WorkspaceNavigationCoordinator;
use std::path::Path;

mod foreground;
mod report;
mod types;
pub use types::{
    DocumentOpenContext, DocumentSelectionError, DocumentSelectionOutcome, DocumentSelectionReport,
    SelectionIntent, TextAccessPolicy, UnavailableDocumentEffect,
};

impl WorkspaceNavigationCoordinator {
    pub fn select_document(
        &mut self,
        path: &Path,
        intent: SelectionIntent,
        mut context: DocumentOpenContext<'_>,
    ) -> DocumentSelectionReport {
        match intent {
            SelectionIntent::Background => self.background_document(path, &mut context),
            SelectionIntent::Foreground => {
                expand_ancestors(path, context.workspace);
                self.foreground_document(path, &mut context)
            }
        }
    }

    fn background_document(
        &mut self,
        path: &Path,
        context: &mut DocumentOpenContext<'_>,
    ) -> DocumentSelectionReport {
        if self.registry.first_registered(path).is_some() {
            return DocumentSelectionReport::new(DocumentSelectionOutcome::BackgroundExisting);
        }
        self.owner_registry_step(|registry| registry.append_unloaded(path));
        let mut report = DocumentSelectionReport::new(DocumentSelectionOutcome::AppendedUnloaded);
        report.background_effects();
        self.save_document_append(context, &mut report);
        report
    }

    fn save_document_append(
        &self,
        context: &mut DocumentOpenContext<'_>,
        report: &mut DocumentSelectionReport,
    ) {
        report.append_save = Some(context.store.save(
            &self.registry,
            context.groups,
            context.documents,
            context.workspace,
            context.settings_save_error,
        ));
    }
}

fn expand_ancestors(path: &Path, workspace: &mut crate::WorkspaceSaveInput) {
    let mut parent = path.parent();
    while let Some(directory) = parent {
        if !directory.as_os_str().is_empty() {
            workspace.expanded_directories.insert(directory.to_owned());
        }
        parent = directory.parent();
    }
}

#[cfg(test)]
mod tests;
