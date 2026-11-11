use crate::root_runtime::AppDomainError;
use std::{error::Error, fmt};

#[derive(Debug)]
pub(crate) struct NativeFrameError {
    pub(super) reason: &'static str,
    pub(super) rejected: Option<RejectedPasses>,
}

#[derive(Debug)]
pub(super) struct RejectedPasses {
    pub(super) recorded: usize,
    pub(super) completed: Option<u64>,
    pub(super) errors: Vec<(usize, AppDomainError)>,
}

impl fmt::Display for NativeFrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "native frame: {}", self.reason)?;
        if let Some(rejected) = &self.rejected {
            write!(
                f,
                "; root passes recorded={}, completed={:?}, errors={:?}",
                rejected.recorded, rejected.completed, rejected.errors
            )?;
        }
        Ok(())
    }
}

impl Error for NativeFrameError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.rejected
            .as_ref()?
            .errors
            .first()
            .map(|(_, error)| error as &dyn Error)
    }
}
