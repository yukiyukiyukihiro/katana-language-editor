use std::fmt::{self, Formatter};
use std::path::Path;

use super::FixedSourceHarnessError;
use FixedSourceHarnessError::{
    Canonicalize, CanonicalizeMetadataJson, CargoCommand, CargoFailure, CreateHarnessDirectory,
    DirtyWorktree, GitCommand, GitFailure, HeadMismatch, InvalidMetadataJson, InvalidProfileJson,
    MissingEnvironment, MissingProfileRevision, ProfileRevisionMismatch, ReadCargoLock,
    ReadProfile, SystemTime, WriteManifest, WriteMetadata,
};
use Message::Path as PathMessage;

enum Message<'a> {
    Path(&'static str, &'a Path),
    Text(&'static str),
    MissingEnvironment(&'static str),
    Revision(&'static str, &'a str, &'static str),
    CommandStart(&'static str, &'static str),
    CommandFailure(&'static str, &'static str, Option<i32>, &'a str),
    DirtyWorktree(&'a str),
}

pub(super) fn fmt(error: &FixedSourceHarnessError, formatter: &mut Formatter<'_>) -> fmt::Result {
    match message(error)? {
        Message::Path(label, path) => write!(formatter, "{label} {}", path.display()),
        Message::Text(text) => formatter.write_str(text),
        Message::MissingEnvironment(variable) => {
            write!(
                formatter,
                "required environment variable {variable} is not set"
            )
        }
        Message::Revision(label, actual, expected) => {
            write!(
                formatter,
                "{label} {actual} does not match fixed revision {expected}"
            )
        }
        Message::CommandStart(prefix, command) => {
            write!(formatter, "failed to start {prefix}{command}")
        }
        Message::CommandFailure(prefix, command, status, stderr) => {
            write!(formatter, "{prefix}{command} failed ({status:?}): {stderr}")
        }
        Message::DirtyWorktree(status) => write!(formatter, "KatanA worktree is dirty: {status}"),
    }
}

fn message(error: &FixedSourceHarnessError) -> Result<Message<'_>, fmt::Error> {
    let message = match error {
        Canonicalize { path, .. } => PathMessage("cannot canonicalize", path),
        ReadProfile { path, .. } => PathMessage("cannot read source-closure profile", path),
        InvalidProfileJson { path, .. } => PathMessage("invalid source-closure profile JSON", path),
        MissingProfileRevision { path } => {
            PathMessage("source-closure profile has no katana_revision:", path)
        }
        CreateHarnessDirectory { path, .. } => PathMessage("cannot create harness directory", path),
        WriteManifest { path, .. } => PathMessage("cannot write generated manifest", path),
        WriteMetadata { path, .. } => PathMessage("cannot write cargo metadata", path),
        ReadCargoLock { path, .. } => PathMessage("cannot read generated Cargo.lock", path),
        InvalidMetadataJson { path, .. } => {
            PathMessage("cargo metadata returned invalid JSON", path)
        }
        CanonicalizeMetadataJson { path, .. } => {
            PathMessage("cannot canonicalize cargo metadata JSON", path)
        }
        MissingEnvironment { .. }
        | ProfileRevisionMismatch { .. }
        | HeadMismatch { .. }
        | GitCommand { .. }
        | CargoCommand { .. }
        | GitFailure { .. }
        | CargoFailure { .. }
        | DirtyWorktree { .. }
        | SystemTime { .. } => return runtime_message(error),
    };
    Ok(message)
}

fn runtime_message(error: &FixedSourceHarnessError) -> Result<Message<'_>, fmt::Error> {
    Ok(match error {
        MissingEnvironment { variable } => Message::MissingEnvironment(variable),
        ProfileRevisionMismatch { expected, actual } | HeadMismatch { expected, actual } => {
            Message::Revision(revision_label(error), actual, expected)
        }
        GitCommand { command, .. } | CargoCommand { command, .. } => {
            Message::CommandStart(command_prefix(error), command)
        }
        GitFailure {
            command,
            status,
            stderr,
        }
        | CargoFailure {
            command,
            status,
            stderr,
        } => Message::CommandFailure(command_prefix(error), command, *status, stderr),
        DirtyWorktree { status } => Message::DirtyWorktree(status),
        SystemTime { .. } => Message::Text("system clock is before the Unix epoch"),
        _ => return Err(fmt::Error),
    })
}

fn revision_label(error: &FixedSourceHarnessError) -> &'static str {
    if matches!(error, HeadMismatch { .. }) {
        "KatanA HEAD"
    } else {
        "profile revision"
    }
}

fn command_prefix(error: &FixedSourceHarnessError) -> &'static str {
    if matches!(error, GitCommand { .. } | GitFailure { .. }) {
        "git "
    } else {
        ""
    }
}
