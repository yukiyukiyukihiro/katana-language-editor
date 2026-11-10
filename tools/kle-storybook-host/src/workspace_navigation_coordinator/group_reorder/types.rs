use crate::{DocumentAdmissionError, TextReorderOutcome, WorkspaceSaveReport};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentReorderDiagnostic {
    TabMoveChecksumSkipDeclared,
}

impl DocumentReorderDiagnostic {
    pub fn metric_name(self) -> &'static str {
        "diagram_cache_skipped_by_tab_switch"
    }

    pub fn message(self) -> &'static str {
        "diagram svg cache"
    }

    pub fn scope(self) -> &'static str {
        "host_reorder_glue_only"
    }
}

#[derive(Debug)]
pub struct DocumentReorderReport {
    pub model_outcome: TextReorderOutcome,
    pub diagnostic: DocumentReorderDiagnostic,
    pub persistence: Result<WorkspaceSaveReport, DocumentAdmissionError>,
}
