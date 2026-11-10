use std::{cell::RefCell, rc::Rc};

use arboard::Clipboard;
use thiserror::Error;

use crate::image_clipboard::CapturedPaste;

#[derive(Debug, Error)]
pub enum ClipboardError {
    #[error("clipboard is not connected")]
    Unconfigured,
    #[error("system clipboard operation failed: {source}")]
    Backend {
        #[source]
        source: arboard::Error,
    },
    #[error("clipboard image payload failed: {message}")]
    ImagePayload { message: String },
}

#[derive(Clone)]
pub(crate) struct ClipboardState {
    backend: Rc<RefCell<Option<Clipboard>>>,
    enabled: bool,
    pending_write: Option<String>,
}

impl ClipboardState {
    pub(crate) fn disabled() -> Self {
        Self {
            backend: Rc::new(RefCell::new(None)),
            enabled: false,
            pending_write: None,
        }
    }

    pub(crate) fn system() -> Self {
        Self {
            backend: Rc::new(RefCell::new(None)),
            enabled: true,
            pending_write: None,
        }
    }

    pub(crate) fn read_text(&mut self) -> Result<String, ClipboardError> {
        if let Some(pending) = &self.pending_write {
            return Ok(pending.clone());
        }
        if !self.enabled {
            return Err(ClipboardError::Unconfigured);
        }
        self.with_backend(Clipboard::get_text)
    }

    pub(crate) fn read_paste(&mut self) -> Result<CapturedPaste, ClipboardError> {
        if self.pending_write.is_some() {
            return self.read_text().map(CapturedPaste::Text);
        }
        if !self.enabled {
            return Err(ClipboardError::Unconfigured);
        }
        self.with_backend(|clipboard| Ok(CapturedPaste::capture(clipboard)))?
    }

    pub(crate) fn has_image_payload(&mut self) -> bool {
        if !self.enabled {
            return false;
        }
        self.with_backend(|clipboard| {
            Ok(CapturedPaste::image_probe(CapturedPaste::capture(
                clipboard,
            )))
        })
        .unwrap_or(false)
    }

    pub(crate) fn read_image_payload(
        &mut self,
    ) -> Result<crate::image_clipboard::ClipboardImagePayload, ClipboardError> {
        if !self.enabled {
            return Err(ClipboardError::Unconfigured);
        }
        let captured = self.with_backend(|clipboard| Ok(CapturedPaste::capture(clipboard)))?;
        CapturedPaste::image_read(captured)
    }

    pub(crate) fn prepare_write(&mut self, text: String) -> Result<(), ClipboardError> {
        if !self.enabled {
            return Err(ClipboardError::Unconfigured);
        }
        self.pending_write = Some(text);
        Ok(())
    }

    pub(crate) fn has_pending_write(&self) -> bool {
        self.pending_write.is_some()
    }

    pub(crate) fn flush_write(&mut self) -> Result<(), ClipboardError> {
        let Some(pending) = self.pending_write.clone() else {
            return Ok(());
        };
        if !self.enabled {
            return Err(ClipboardError::Unconfigured);
        }
        self.with_backend(|clipboard| clipboard.set_text(pending))?;
        self.pending_write = None;
        Ok(())
    }

    fn with_backend<T>(
        &mut self,
        operation: impl FnOnce(&mut Clipboard) -> Result<T, arboard::Error>,
    ) -> Result<T, ClipboardError> {
        let mut backend = self.backend.borrow_mut();
        if backend.is_none() {
            *backend = Some(Clipboard::new().map_err(|source| ClipboardError::Backend { source })?);
        }
        operation(backend.as_mut().ok_or(ClipboardError::Unconfigured)?)
            .map_err(|source| ClipboardError::Backend { source })
    }

    #[cfg(test)]
    pub(crate) fn shares_backend_with(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.backend, &other.backend)
    }

    #[cfg(test)]
    pub(crate) fn backend_is_uninitialized(&self) -> bool {
        self.backend.borrow().is_none()
    }
}

#[cfg(test)]
#[path = "clipboard/tests.rs"]
mod tests;
