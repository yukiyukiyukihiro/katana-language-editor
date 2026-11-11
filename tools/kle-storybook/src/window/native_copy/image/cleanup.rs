use super::super::TestResult;
use std::{any::Any, error::Error, fmt, panic::resume_unwind};

enum Original {
    Completed,
    Error(Box<dyn Error>),
    Panicked(Box<dyn Any + Send>),
}

struct CleanupFailure {
    original: Original,
    failures: Vec<Box<dyn Error>>,
}

pub(in super::super) fn construction_failed<T, U>(
    failed: std::thread::Result<TestResult<T>>,
    directory: tempfile::TempDir,
) -> TestResult<U> {
    let closed = directory.close().map_err(Into::into);
    settle(failed, vec![closed])?;
    Err("unexpected successful construction in failure cleanup".into())
}

pub(in super::super) fn settle<T>(
    observed: std::thread::Result<TestResult<T>>,
    cleanup: Vec<TestResult>,
) -> TestResult<T> {
    let failures: Vec<_> = cleanup.into_iter().filter_map(Result::err).collect();
    if failures.is_empty() {
        return match observed {
            Ok(result) => result,
            Err(payload) => resume_unwind(payload),
        };
    }
    let original = match observed {
        Ok(Ok(_)) => Original::Completed,
        Ok(Err(error)) => Original::Error(error),
        Err(payload) => Original::Panicked(payload),
    };
    Err(Box::new(CleanupFailure { original, failures }))
}

impl fmt::Display for CleanupFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.original {
            Original::Completed => write!(f, "operation succeeded")?,
            Original::Error(error) => write!(f, "operation failed: {error}")?,
            Original::Panicked(payload) => {
                write!(
                    f,
                    "operation panicked: {}",
                    panic_description(payload.as_ref())
                )?;
            }
        }
        write!(f, "; cleanup failed: {:?}", self.failures)
    }
}

impl fmt::Debug for CleanupFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl Error for CleanupFailure {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match &self.original {
            Original::Error(error) => Some(error.as_ref()),
            _ => self.failures.first().map(Box::as_ref),
        }
    }
}

fn panic_description(payload: &(dyn Any + Send)) -> String {
    if let Some(message) = payload.downcast_ref::<String>() {
        message.clone()
    } else if let Some(message) = payload.downcast_ref::<&str>() {
        (*message).to_owned()
    } else {
        format!("non-string payload type {:?}", payload.type_id())
    }
}
