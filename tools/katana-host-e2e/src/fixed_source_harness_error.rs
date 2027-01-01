use std::{io, path::PathBuf};

#[path = "fixed_source_harness_error_display.rs"]
mod display;

#[derive(Debug)]
pub enum FixedSourceHarnessError {
    MissingEnvironment {
        variable: &'static str,
    },
    Canonicalize {
        path: PathBuf,
        source: io::Error,
    },
    ReadProfile {
        path: PathBuf,
        source: io::Error,
    },
    InvalidProfileJson {
        path: PathBuf,
        source: serde_json::Error,
    },
    MissingProfileRevision {
        path: PathBuf,
    },
    ProfileRevisionMismatch {
        expected: &'static str,
        actual: String,
    },
    GitCommand {
        command: &'static str,
        source: io::Error,
    },
    GitFailure {
        command: &'static str,
        status: Option<i32>,
        stderr: String,
    },
    HeadMismatch {
        expected: &'static str,
        actual: String,
    },
    DirtyWorktree {
        status: String,
    },
    CreateHarnessDirectory {
        path: PathBuf,
        source: io::Error,
    },
    SystemTime {
        source: std::time::SystemTimeError,
    },
    WriteManifest {
        path: PathBuf,
        source: io::Error,
    },
    CargoCommand {
        command: &'static str,
        source: io::Error,
    },
    CargoFailure {
        command: &'static str,
        status: Option<i32>,
        stderr: String,
    },
    WriteMetadata {
        path: PathBuf,
        source: io::Error,
    },
    ReadCargoLock {
        path: PathBuf,
        source: io::Error,
    },
    InvalidMetadataJson {
        path: PathBuf,
        source: serde_json::Error,
    },
    CanonicalizeMetadataJson {
        path: PathBuf,
        source: serde_json::Error,
    },
}

impl std::fmt::Display for FixedSourceHarnessError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        display::fmt(self, formatter)
    }
}

impl std::error::Error for FixedSourceHarnessError {}
