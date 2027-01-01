use std::{error::Error, fmt};

#[derive(Debug)]
pub(crate) struct RawDebugError<E> {
    raw: E,
}

impl<E> RawDebugError<E> {
    pub(crate) fn new(raw: E) -> Self {
        Self { raw }
    }

    pub(crate) fn raw(&self) -> &E {
        &self.raw
    }
}

impl<E: fmt::Debug> fmt::Display for RawDebugError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.raw())
    }
}

impl<E: fmt::Debug + 'static> Error for RawDebugError<E> {}
