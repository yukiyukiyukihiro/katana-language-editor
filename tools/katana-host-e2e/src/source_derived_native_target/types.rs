use serde::Deserialize;
use std::fmt;
use std::path::PathBuf;

pub struct SourceDerivedNativeTarget;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SourceDerivedNativeTargetRecord {
    pub(super) schema_version: String,
    pub(super) generated_by: String,
    pub(super) katana_revision: String,
    pub(super) profile_fingerprint: String,
    pub(super) source_span_digest: String,
    pub(super) role_digest: String,
    pub(super) name_digests: Vec<String>,
}

#[derive(Debug)]
pub enum SourceDerivedNativeTargetError {
    ReadRecord {
        path: PathBuf,
        source: std::io::Error,
    },
    InvalidRecord {
        path: PathBuf,
        source: serde_json::Error,
    },
    RecordFieldMismatch(&'static str),
    InvalidDigest(&'static str),
    ReadProfile {
        path: PathBuf,
        source: std::io::Error,
    },
    InvalidProfile {
        path: PathBuf,
        source: serde_json::Error,
    },
    MissingProfileFingerprint {
        path: PathBuf,
    },
    ProfileFingerprintMismatch {
        expected: String,
        actual: String,
    },
    SourceGitUnavailable,
    SourceRevisionUnavailable,
    SourceRevisionMismatch {
        expected: &'static str,
        actual: String,
    },
    SourceWorktreeUnavailable,
    SourceWorktreeDirty,
    SourceHeadAttached,
    SourceHeadUnavailable,
}

impl fmt::Display for SourceDerivedNativeTargetError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ReadRecord { .. }
            | Self::InvalidRecord { .. }
            | Self::RecordFieldMismatch(_)
            | Self::InvalidDigest(_) => format_record_error(self, formatter),
            Self::ReadProfile { .. }
            | Self::InvalidProfile { .. }
            | Self::MissingProfileFingerprint { .. }
            | Self::ProfileFingerprintMismatch { .. } => format_profile_error(self, formatter),
            Self::SourceGitUnavailable
            | Self::SourceRevisionUnavailable
            | Self::SourceRevisionMismatch { .. }
            | Self::SourceWorktreeUnavailable
            | Self::SourceWorktreeDirty
            | Self::SourceHeadAttached
            | Self::SourceHeadUnavailable => format_source_error(self, formatter),
        }
    }
}

fn format_record_error(
    error: &SourceDerivedNativeTargetError,
    formatter: &mut fmt::Formatter<'_>,
) -> fmt::Result {
    match error {
        SourceDerivedNativeTargetError::ReadRecord { .. } => {
            write!(formatter, "cannot read generated target record")
        }
        SourceDerivedNativeTargetError::InvalidRecord { .. } => {
            write!(formatter, "invalid generated target record JSON")
        }
        SourceDerivedNativeTargetError::RecordFieldMismatch(field) => {
            write!(
                formatter,
                "generated target record field {field} is invalid"
            )
        }
        SourceDerivedNativeTargetError::InvalidDigest(field) => {
            write!(
                formatter,
                "generated target record field {field} is not a SHA-256 digest"
            )
        }
        _ => Err(fmt::Error),
    }
}

fn format_profile_error(
    error: &SourceDerivedNativeTargetError,
    formatter: &mut fmt::Formatter<'_>,
) -> fmt::Result {
    match error {
        SourceDerivedNativeTargetError::ReadProfile { .. } => {
            write!(formatter, "cannot read source-closure profile")
        }
        SourceDerivedNativeTargetError::InvalidProfile { .. } => {
            write!(formatter, "invalid source-closure profile JSON")
        }
        SourceDerivedNativeTargetError::MissingProfileFingerprint { .. } => {
            formatter.write_str("source-closure profile has no release profile fingerprint")
        }
        SourceDerivedNativeTargetError::ProfileFingerprintMismatch { expected, actual } => {
            write!(
                formatter,
                "profile fingerprint {actual} does not match record {expected}"
            )
        }
        _ => Err(fmt::Error),
    }
}

fn format_source_error(
    error: &SourceDerivedNativeTargetError,
    formatter: &mut fmt::Formatter<'_>,
) -> fmt::Result {
    match error {
        SourceDerivedNativeTargetError::SourceGitUnavailable => {
            formatter.write_str("cannot invoke fixed KatanA Git check")
        }
        SourceDerivedNativeTargetError::SourceRevisionUnavailable => {
            formatter.write_str("cannot verify fixed KatanA revision")
        }
        SourceDerivedNativeTargetError::SourceRevisionMismatch { expected, actual } => {
            write!(
                formatter,
                "fixed KatanA revision {actual} does not match {expected}"
            )
        }
        SourceDerivedNativeTargetError::SourceWorktreeUnavailable => {
            formatter.write_str("cannot verify fixed KatanA worktree state")
        }
        SourceDerivedNativeTargetError::SourceWorktreeDirty => {
            write!(formatter, "fixed KatanA worktree is not clean")
        }
        SourceDerivedNativeTargetError::SourceHeadAttached => {
            write!(formatter, "fixed KatanA HEAD is not detached")
        }
        SourceDerivedNativeTargetError::SourceHeadUnavailable => {
            formatter.write_str("cannot verify fixed KatanA HEAD state")
        }
        _ => Err(fmt::Error),
    }
}

impl std::error::Error for SourceDerivedNativeTargetError {}

#[cfg(test)]
mod tests {
    use super::SourceDerivedNativeTargetError;
    use std::path::PathBuf;

    #[test]
    fn errors_do_not_display_raw_paths() {
        let error = SourceDerivedNativeTargetError::MissingProfileFingerprint {
            path: PathBuf::from("/private/source-closure-profile.json"),
        };
        assert!(
            !error
                .to_string()
                .contains("/private/source-closure-profile.json")
        );
    }
}
