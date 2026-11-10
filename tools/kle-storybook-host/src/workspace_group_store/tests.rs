use super::*;
use crate::text_document_registry::{PersistentDocument, RegistryPersistentSnapshot};
use serde_json::Value;
use std::{error::Error, fs, path::Path, path::PathBuf};

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

mod admission;
mod collisions;
mod fixture;
mod invariants;
mod literals;
mod mkdir;
mod preservation;
mod session;
mod skips;

fn read_json(path: &Path) -> TestResult<Value> {
    Ok(serde_json::from_str(&fs::read_to_string(path)?)?)
}

fn failure(report: &WorkspaceSaveReport, stage: SaveStage) -> bool {
    report.attempts.iter().any(|attempt| {
        attempt.stage == stage
            && matches!(attempt.outcome, SaveOutcome::Failed(SaveFailure::Io { .. }))
    })
}

fn succeeded(report: &WorkspaceSaveReport, stage: SaveStage) -> bool {
    report
        .attempts
        .iter()
        .any(|attempt| attempt.stage == stage && matches!(attempt.outcome, SaveOutcome::Succeeded))
}

fn skipped(report: &WorkspaceSaveReport, stage: SaveStage, reason: SaveSkip) -> bool {
    report.attempts.iter().any(|attempt| {
        attempt.stage == stage
            && matches!(attempt.outcome, SaveOutcome::Skipped(actual) if actual == reason)
    })
}
