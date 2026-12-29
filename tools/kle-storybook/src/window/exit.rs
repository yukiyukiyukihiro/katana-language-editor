use crate::app_update_fence::FrameRegression;
use crate::root_runtime::{RawDebugError, StorybookRootError};
use std::{error::Error, fmt, sync::Mutex};

#[derive(Debug)]
pub(crate) enum WindowLifecycleFailure {
    Frame(RawDebugError<FrameRegression>),
    Host(StorybookRootError),
    Functional(crate::functional_run::FunctionalRunError),
    Coordinator(super::coordinator::NativeFrameError),
    #[cfg(feature = "native-acceptance")]
    NativeEvidence(std::io::Error),
}

impl From<crate::functional_run::FunctionalRunError> for WindowLifecycleFailure {
    fn from(error: crate::functional_run::FunctionalRunError) -> Self {
        match error {
            crate::functional_run::FunctionalRunError::Frame(error) => Self::Frame(error),
            crate::functional_run::FunctionalRunError::Host(error) => Self::Host(error),
            error => Self::Functional(error),
        }
    }
}

#[derive(Debug)]
pub(super) struct NativeHostCreationError(pub(super) StorybookRootError);

#[derive(Debug)]
pub(crate) struct WindowExitError {
    pub(super) lifecycle: Option<WindowLifecycleFailure>,
    pub(super) native: Option<Box<eframe::Error>>,
    pub(super) poisoned: bool,
}

impl WindowExitError {
    pub(crate) fn lifecycle(&self) -> Option<&WindowLifecycleFailure> {
        self.lifecycle.as_ref()
    }
    pub(crate) fn native(&self) -> Option<&eframe::Error> {
        self.native.as_deref()
    }
    pub(crate) const fn poisoned(&self) -> bool {
        self.poisoned
    }
}

pub(super) fn record_first(
    slot: &Mutex<Option<WindowLifecycleFailure>>,
    error: WindowLifecycleFailure,
) {
    let mut slot = match slot.lock() {
        Ok(slot) => slot,
        Err(poisoned) => poisoned.into_inner(),
    };
    if slot.is_none() {
        *slot = Some(error);
    }
}

pub(super) fn has_failure(slot: &Mutex<Option<WindowLifecycleFailure>>) -> bool {
    /* WHY: poison 時も失敗扱いとし、詳細は finish_native で回収する。 */
    !matches!(slot.lock(), Ok(guard) if guard.is_none())
}

#[cfg(test)]
pub(super) fn take_lifecycle_error(
    slot: &Mutex<Option<WindowLifecycleFailure>>,
) -> Result<(), WindowExitError> {
    finish_native(slot, Ok(()))
}

pub(super) fn finish_native(
    slot: &Mutex<Option<WindowLifecycleFailure>>,
    result: Result<(), eframe::Error>,
) -> Result<(), WindowExitError> {
    let (lifecycle, poisoned) = match slot.lock() {
        Ok(mut slot) => (slot.take(), false),
        Err(poisoned) => (poisoned.into_inner().take(), true),
    };
    let native = result.err().map(Box::new);
    if lifecycle.is_none() && native.is_none() && !poisoned {
        return Ok(());
    }
    Err(WindowExitError {
        lifecycle,
        native,
        poisoned,
    })
}

impl fmt::Display for WindowLifecycleFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Frame(error) => fmt::Display::fmt(error, f),
            Self::Host(error) => fmt::Display::fmt(error, f),
            Self::Functional(error) => fmt::Display::fmt(error, f),
            Self::Coordinator(error) => fmt::Display::fmt(error, f),
            #[cfg(feature = "native-acceptance")]
            Self::NativeEvidence(error) => fmt::Display::fmt(error, f),
        }
    }
}
impl Error for WindowLifecycleFailure {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(match self {
            Self::Frame(error) => error,
            Self::Host(error) => error,
            Self::Functional(error) => error,
            Self::Coordinator(error) => error,
            #[cfg(feature = "native-acceptance")]
            Self::NativeEvidence(error) => error,
        })
    }
}
impl fmt::Display for NativeHostCreationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}
impl Error for NativeHostCreationError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.0)
    }
}
impl fmt::Display for WindowExitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(error) = self.lifecycle() {
            write!(f, "{error}")?;
        }
        if let Some(error) = self.native() {
            write!(f, "; native: {error}")?;
        }
        if self.poisoned() {
            f.write_str("; interactive Storybook lifecycle error state was poisoned")?;
        }
        Ok(())
    }
}
impl Error for WindowExitError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.lifecycle()
            .map(|error| error as &(dyn Error + 'static))
            .or_else(|| self.native().map(|error| error as &(dyn Error + 'static)))
    }
}
