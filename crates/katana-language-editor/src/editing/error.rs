use thiserror::Error;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum EditingError {
    #[error("byte offset {offset} is not a valid UTF-8 boundary for text of length {len}")]
    InvalidByteOffset { offset: usize, len: usize },
    #[error("document is read-only")]
    ReadOnly,
    #[error("stale revision: expected {expected}, got {actual}")]
    StaleRevision { expected: u64, actual: u64 },
    #[error("document text or selection does not match transaction preimage")]
    PreimageMismatch,
    #[error("document revision overflow")]
    RevisionOverflow,
    #[error("document byte length overflow")]
    TextLengthOverflow,
    #[error("no transaction is available")]
    EmptyHistory,
}
