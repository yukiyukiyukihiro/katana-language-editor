use crate::HostError;
use std::path::PathBuf;

#[derive(Clone, Copy)]
pub(crate) enum RegisteredContent {
    Unloaded,
    Text,
}

pub(crate) struct RegisteredDocument {
    pub(crate) slot: usize,
    pub(crate) content: RegisteredContent,
}

#[derive(Debug, thiserror::Error)]
#[error("registered slot {slot} is outside registry length {len}")]
pub(crate) struct RegisteredSlotError {
    pub(crate) slot: usize,
    pub(crate) len: usize,
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum RequestedMaterializeError {
    #[error(transparent)]
    InvalidSlot(#[from] RegisteredSlotError),
    #[error("slot {slot} path {registered:?} differs from request {requested:?}")]
    PathMismatch {
        slot: usize,
        registered: PathBuf,
        requested: PathBuf,
    },
    #[error(transparent)]
    Host(#[from] HostError),
}
