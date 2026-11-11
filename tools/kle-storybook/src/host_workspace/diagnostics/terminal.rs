use super::record::DiagnosticSample;
use crate::root_runtime::AppDomainError;
use std::{error::Error, fmt, io, sync::Arc};

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum DeliveryPhase {
    Write,
    Flush,
}

#[derive(Debug)]
pub(crate) struct DeliveryFailure {
    pub(crate) sample: Arc<DiagnosticSample>,
    pub(crate) phase: DeliveryPhase,
    pub(crate) source: io::Error,
}

#[derive(Debug)]
pub(crate) enum PrimaryFailure {
    Domain(AppDomainError),
    EffectFault(Arc<DiagnosticSample>),
    Delivery(DeliveryFailure),
}

#[derive(Debug, Default)]
pub(crate) struct TerminalBoundary {
    pub(crate) samples: Vec<Arc<DiagnosticSample>>,
    pub(crate) acked_prefix: usize,
}

#[derive(Debug)]
pub(crate) struct AppTerminalFailure {
    pub(crate) primary: PrimaryFailure,
    pub(crate) secondary_delivery: Option<DeliveryFailure>,
    pub(crate) boundary: TerminalBoundary,
    pub(crate) prior_latest_operation_failure: Option<Arc<DiagnosticSample>>,
}

#[derive(Debug, Clone)]
pub(crate) struct StorybookRootError(pub(crate) Arc<AppTerminalFailure>);

impl AppTerminalFailure {
    pub(crate) fn delivery(&self) -> Option<&DeliveryFailure> {
        match &self.primary {
            PrimaryFailure::Delivery(error) => Some(error),
            _ => self.secondary_delivery.as_ref(),
        }
    }

    pub(crate) fn latest_failure(&self) -> Option<&Arc<DiagnosticSample>> {
        self.delivery()
            .map(|failure| &failure.sample)
            .or_else(|| {
                self.boundary
                    .samples
                    .iter()
                    .rev()
                    .find(|sample| sample.disposition != super::record::Disposition::Observed)
            })
            .or(self.prior_latest_operation_failure.as_ref())
    }
}

impl fmt::Display for DeliveryFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "diagnostic {:?} failed: {}; {:?}",
            self.phase, self.source, self.sample
        )
    }
}
impl Error for DeliveryFailure {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.source)
    }
}

impl fmt::Display for PrimaryFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Domain(error) => fmt::Display::fmt(error, f),
            Self::EffectFault(sample) => write!(f, "workspace diagnostic fault: {sample:?}"),
            Self::Delivery(error) => fmt::Display::fmt(error, f),
        }
    }
}
impl Error for PrimaryFailure {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Domain(error) => Some(error),
            Self::Delivery(error) => Some(error),
            Self::EffectFault(_) => None,
        }
    }
}

impl fmt::Display for AppTerminalFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (diagnostics {}/{})",
            self.primary,
            self.boundary.acked_prefix,
            self.boundary.samples.len()
        )?;
        if let Some(secondary) = &self.secondary_delivery {
            write!(f, "; secondary: {secondary}")?;
        }
        if let Some(latest) = self.latest_failure() {
            write!(f, "; latest: {latest:?}")?;
        }
        Ok(())
    }
}
impl Error for AppTerminalFailure {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.primary)
    }
}
impl fmt::Display for StorybookRootError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}
impl Error for StorybookRootError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self.0.as_ref())
    }
}
