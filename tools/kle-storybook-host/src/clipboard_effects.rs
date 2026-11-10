use crate::{FunctionalEditorHost, HostError, clipboard::ClipboardState, host::State};
use katana_language_editor::editing::{ByteSelection, EditTransaction, EditingError};
use katana_ui_core::text_surface::TextSurfaceClipboardOperation;

impl FunctionalEditorHost {
    pub fn with_system_clipboard(self) -> Self {
        self.shared().borrow_mut().clipboard = ClipboardState::system();
        self
    }

    pub fn with_image_asset_settings(self, settings: crate::ImageAssetSettings) -> Self {
        self.shared().borrow_mut().image_ingest.settings = settings;
        self
    }
}

impl State {
    pub(crate) fn apply_clipboard(
        &mut self,
        operation: TextSurfaceClipboardOperation,
        selection: ByteSelection,
    ) -> Result<(), HostError> {
        self.check_history_restore()?;
        let selection = selection.validate(self.snapshot.text())?;
        if selection.range() != self.snapshot.selection().range() {
            return Err(HostError::StaleClipboardSelection);
        }
        match operation {
            TextSurfaceClipboardOperation::Copy => self.prepare_copy(selection),
            TextSurfaceClipboardOperation::Cut => self.prepare_cut(selection),
            TextSurfaceClipboardOperation::Paste => self.prepare_paste(),
        }
    }

    fn prepare_copy(&mut self, selection: ByteSelection) -> Result<(), HostError> {
        if !selection.range().is_empty() {
            let text = self.snapshot.text()[selection.range()].to_owned();
            self.clipboard.prepare_write(text)?;
        }
        Ok(())
    }

    fn prepare_cut(&mut self, selection: ByteSelection) -> Result<(), HostError> {
        self.require_editable_clipboard()?;
        if selection.range().is_empty() {
            return Ok(());
        }
        self.prepare_copy(selection)?;
        self.replace_clipboard_selection("")
    }

    fn prepare_paste(&mut self) -> Result<(), HostError> {
        self.require_editable_clipboard()?;
        if self.image_ingest.has_pending() {
            return Err(crate::image_asset_io::ImageAssetError::ConflictingBatch.into());
        }
        let captured = self.clipboard.read_paste()?;
        self.apply_captured_paste(captured)
    }

    pub(crate) fn ingest_clipboard_image(&mut self) -> Result<(), HostError> {
        self.check_history_restore()?;
        if self.clipboard.has_pending_write() {
            return Err(HostError::MixedExternalWrites);
        }
        if !self.clipboard.has_image_payload() {
            return Ok(());
        }
        let payload = self.clipboard.read_image_payload()?;
        self.prepare_image(payload)
    }

    pub(crate) fn apply_captured_paste(
        &mut self,
        captured: crate::image_clipboard::CapturedPaste,
    ) -> Result<(), HostError> {
        self.require_editable_clipboard()?;
        match captured {
            crate::image_clipboard::CapturedPaste::Text(text) if text.is_empty() => Ok(()),
            crate::image_clipboard::CapturedPaste::Text(text) => {
                self.replace_clipboard_selection(&text)
            }
            crate::image_clipboard::CapturedPaste::Image(payload) => self.prepare_image(payload),
        }
    }

    fn require_editable_clipboard(&self) -> Result<(), HostError> {
        if self.snapshot.is_read_only() {
            return Err(EditingError::ReadOnly.into());
        }
        Ok(())
    }

    fn replace_clipboard_selection(&mut self, text: &str) -> Result<(), HostError> {
        let transaction = EditTransaction::replace_selection(self.snapshot(), text)?;
        self.apply_transaction(transaction)
    }

    pub(crate) fn flush_external_io(&mut self) -> Result<(), HostError> {
        let writes = usize::from(self.storage.has_pending_save())
            + usize::from(self.clipboard.has_pending_write())
            + usize::from(self.image_ingest.has_pending());
        if writes > 1 {
            return Err(HostError::MixedExternalWrites);
        }
        if let Some(pending) = self.image_ingest.take_pending() {
            return pending.publish().map_err(HostError::from);
        }
        self.flush_save()?;
        self.clipboard.flush_write()?;
        Ok(())
    }
}
