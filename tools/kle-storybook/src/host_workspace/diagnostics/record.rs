use super::super::reports::WorkspacePollReport;
use kle_storybook_host::{
    WorkspaceBootstrapReport, WorkspaceDialogOutcome, WorkspaceEffectOutcome,
    WorkspaceReportReceipt,
};
use std::fmt;

pub(crate) enum DiagnosticRecord {
    Bootstrap(WorkspaceBootstrapReport),
    Poll(WorkspacePollReport),
    Effect {
        frame: u64,
        outcome: WorkspaceEffectOutcome,
    },
    TabEffect {
        frame: u64,
        receipt: WorkspaceReportReceipt,
    },
    DialogEffect {
        frame: u64,
        outcome: WorkspaceDialogOutcome,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Disposition {
    Observed,
    KnownFailure,
    Fatal,
}

pub(crate) struct DiagnosticSample {
    pub(crate) record: DiagnosticRecord,
    pub(crate) disposition: Disposition,
}

impl DiagnosticSample {
    pub(super) fn new(record: DiagnosticRecord) -> Self {
        let disposition = super::classify::classify(&record);
        Self {
            record,
            disposition,
        }
    }
}

impl fmt::Debug for DiagnosticRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bootstrap(report) => f.debug_tuple("Bootstrap").field(report).finish(),
            Self::Poll(report) => f.debug_tuple("Poll").field(report).finish(),
            Self::Effect { frame, outcome } => f
                .debug_struct("Effect")
                .field("frame", frame)
                .field("outcome", outcome)
                .finish(),
            Self::TabEffect { frame, receipt } => f
                .debug_struct("TabEffect")
                .field("frame", frame)
                .field("receipt", receipt)
                .finish(),
            Self::DialogEffect { frame, outcome } => f
                .debug_struct("DialogEffect")
                .field("frame", frame)
                .field("outcome", outcome)
                .finish(),
        }
    }
}

impl fmt::Debug for DiagnosticSample {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DiagnosticSample")
            .field("record", &self.record)
            .field("disposition", &self.disposition)
            .finish()
    }
}
