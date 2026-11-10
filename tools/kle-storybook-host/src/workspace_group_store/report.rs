use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveStage {
    SettingsSerialize,
    SettingsPrepareDir,
    SettingsWrite,
    WorkspaceDecision,
    GlobalDecision,
    GlobalPrepareDir,
    GlobalSerialize,
    GlobalWrite,
    V2Serialize,
    V2PrepareDir,
    V2Write,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveSkip {
    NoWorkspace,
    TemporaryWorkspace,
    UnregisteredWorkspace,
    PriorFailure,
}

#[derive(Debug, thiserror::Error)]
pub enum SaveFailure {
    #[error("session I/O at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("session serialization: {0}")]
    Serialize(#[from] serde_json::Error),
}

#[derive(Debug)]
pub enum SaveOutcome {
    Succeeded,
    Failed(SaveFailure),
    Skipped(SaveSkip),
}

#[derive(Debug)]
pub struct SaveAttempt {
    pub stage: SaveStage,
    pub outcome: SaveOutcome,
}

#[derive(Debug, Default)]
pub struct WorkspaceSaveReport {
    pub attempts: Vec<SaveAttempt>,
}

impl WorkspaceSaveReport {
    pub fn has_failed(&self) -> bool {
        self.attempts
            .iter()
            .any(|attempt| matches!(attempt.outcome, SaveOutcome::Failed(_)))
    }

    pub(super) fn attempt<T>(
        &mut self,
        stage: SaveStage,
        operation: impl FnOnce() -> Result<T, SaveFailure>,
    ) -> Option<T> {
        match operation() {
            Ok(value) => {
                self.success(stage);
                Some(value)
            }
            Err(error) => {
                self.attempts.push(SaveAttempt {
                    stage,
                    outcome: SaveOutcome::Failed(error),
                });
                None
            }
        }
    }

    pub(super) fn success(&mut self, stage: SaveStage) {
        self.attempts.push(SaveAttempt {
            stage,
            outcome: SaveOutcome::Succeeded,
        });
    }

    pub(super) fn skip(&mut self, stage: SaveStage, reason: SaveSkip) {
        self.attempts.push(SaveAttempt {
            stage,
            outcome: SaveOutcome::Skipped(reason),
        });
    }

    pub(super) fn skip_remaining(&mut self, stages: &[SaveStage]) {
        for stage in stages {
            self.skip(*stage, SaveSkip::PriorFailure);
        }
    }

    pub(super) fn last_failure(&self) -> Option<String> {
        self.attempts.iter().rev().find_map(|attempt| {
            if let SaveOutcome::Failed(error) = &attempt.outcome {
                Some(error.to_string())
            } else {
                None
            }
        })
    }
}
