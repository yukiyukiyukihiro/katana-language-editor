use super::types::{
    DocumentSelectionError, DocumentSelectionOutcome, DocumentSelectionReport,
    UnavailableDocumentEffect,
};
use crate::text_document_registry::direct_selection::{
    RegisteredSlotError, RequestedMaterializeError,
};
use std::path::Path;

impl DocumentSelectionReport {
    pub(super) fn new(outcome: DocumentSelectionOutcome) -> Self {
        Self {
            outcome,
            append_save: None,
            unavailable: Vec::new(),
        }
    }

    pub(super) fn foreground_effects(&mut self, appended: bool, path_changed: bool) {
        self.unavailable.extend([
            UnavailableDocumentEffect::Preview,
            UnavailableDocumentEffect::Diagnostics,
            UnavailableDocumentEffect::ScrollToActiveTab,
            UnavailableDocumentEffect::GlobalDocumentSearch,
            UnavailableDocumentEffect::KucLease,
        ]);
        if appended {
            self.unavailable
                .push(UnavailableDocumentEffect::SplitInitialization);
        }
        if path_changed {
            self.unavailable.push(UnavailableDocumentEffect::TocReset);
        }
    }

    pub(super) fn new_failure(outcome: DocumentSelectionOutcome) -> Self {
        let mut report = Self::new(outcome);
        if matches!(
            &report.outcome,
            DocumentSelectionOutcome::ForegroundLoadFailed(_error)
        ) {
            report
                .unavailable
                .push(UnavailableDocumentEffect::CannotOpenStatus);
        }
        report
    }

    pub(super) fn background_effects(&mut self) {
        self.unavailable.extend([
            UnavailableDocumentEffect::Preview,
            UnavailableDocumentEffect::SplitInitialization,
            UnavailableDocumentEffect::Diagnostics,
            UnavailableDocumentEffect::KucLease,
        ]);
    }
}

impl From<RegisteredSlotError> for DocumentSelectionError {
    fn from(error: RegisteredSlotError) -> Self {
        Self::InvalidSlot {
            slot: error.slot,
            len: error.len,
        }
    }
}

pub(super) fn materialize_error(
    error: RequestedMaterializeError,
    path: &Path,
) -> DocumentSelectionError {
    match error {
        RequestedMaterializeError::InvalidSlot(error) => error.into(),
        RequestedMaterializeError::PathMismatch {
            slot,
            registered,
            requested,
        } => DocumentSelectionError::PathMismatch {
            slot,
            registered,
            requested,
        },
        RequestedMaterializeError::Host(source) => DocumentSelectionError::Host {
            requested_path: path.to_owned(),
            source,
        },
    }
}
