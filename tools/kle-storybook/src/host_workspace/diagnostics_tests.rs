use super::{DiagnosticRecord, WorkspaceDiagnosticConsumer};
use crate::root_runtime::{AppDomainError, StorybookEvidenceError};
use kle_storybook_host::{WorkspaceBootstrapReport, WorkspaceEffectOutcome};

#[path = "diagnostics_tests/constructor_matrix.rs"]
mod constructor_matrix;
#[path = "diagnostics_tests/dialog_effects.rs"]
mod dialog_effects;
#[path = "diagnostics_tests/internal_failures.rs"]
mod internal_failures;
#[path = "diagnostics_tests/ownership.rs"]
mod ownership;
#[path = "diagnostics_tests/queued_group.rs"]
mod queued_group;
#[path = "diagnostics_tests/queued_group_real.rs"]
mod queued_group_real;
#[path = "diagnostics_tests/queued_group_single_file.rs"]
mod queued_group_single_file;
#[path = "diagnostics_tests/retention.rs"]
mod retention;
#[path = "diagnostics_tests/tab_effects.rs"]
mod tab_effects;
#[path = "diagnostics_tests/tab_membership.rs"]
mod tab_membership;
#[path = "diagnostics_tests/tab_restore.rs"]
mod tab_restore;
#[path = "diagnostics_tests/total_boundary.rs"]
mod total_boundary;
#[path = "diagnostics_tests/writer.rs"]
mod writer;
#[path = "diagnostics_tests/writer_cases.rs"]
mod writer_cases;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

pub(super) trait FailureResultExt<T, E> {
    fn require_failure(self, message: &'static str) -> TestResult<E>;
}

impl<T, E> FailureResultExt<T, E> for Result<T, E> {
    fn require_failure(self, message: &'static str) -> TestResult<E> {
        match self {
            Err(error) => Ok(error),
            Ok(_) => Err(message.into()),
        }
    }
}
const BACKLOG_OVER_TAIL: usize = 33;
const EFFECT_FRAME: u64 = 7;

fn bootstrap_and(outcomes: Vec<WorkspaceEffectOutcome>) -> Vec<DiagnosticRecord> {
    let mut records = vec![DiagnosticRecord::Bootstrap(
        WorkspaceBootstrapReport::default(),
    )];
    records.extend(effects(outcomes));
    records
}

fn effects(outcomes: Vec<WorkspaceEffectOutcome>) -> Vec<DiagnosticRecord> {
    outcomes
        .into_iter()
        .map(|outcome| DiagnosticRecord::Effect {
            frame: EFFECT_FRAME,
            outcome,
        })
        .collect()
}

fn domain_failure() -> AppDomainError {
    AppDomainError::Evidence(StorybookEvidenceError::NotConsumed)
}

fn consumer() -> TestResult<(tempfile::TempDir, WorkspaceDiagnosticConsumer)> {
    let directory = tempfile::tempdir()?;
    let file = std::fs::File::create(directory.path().join("diagnostics.log"))?;
    Ok((directory, WorkspaceDiagnosticConsumer::new(Box::new(file))))
}
