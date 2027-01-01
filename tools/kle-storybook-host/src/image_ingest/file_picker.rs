use crate::{
    FunctionalEditorHost, HostError,
    host::State,
    image_asset_io::{self, ImageAssetError},
    image_clipboard::{ClipboardImagePayload, ImageFileTypes},
};
use std::path::Path;

impl FunctionalEditorHost {
    pub(crate) fn with_native_image_file_picker(self) -> Self {
        self.shared().borrow_mut().image_ingest.native_file_picker = true;
        self
    }
}

impl State {
    pub(crate) fn can_pick_image_file(&self) -> bool {
        self.image_ingest.native_file_picker
            && !self.snapshot.is_read_only()
            && self.storage.document_path().is_some()
    }

    pub(crate) fn ingest_selected_image_file(&mut self) -> Result<(), HostError> {
        self.check_history_restore()?;
        if !self.can_pick_image_file() {
            return Err(HostError::UnsupportedEvent);
        }
        if self.clipboard.has_pending_write() || self.storage.has_pending_save() {
            return Err(HostError::MixedExternalWrites);
        }
        if self.image_ingest.has_pending() {
            return Err(ImageAssetError::ConflictingBatch.into());
        }
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Images", &ImageFileTypes::EXTENSIONS)
            .pick_file()
        else {
            return Ok(());
        };
        self.prepare_image(read_selected_image(&path)?)
    }
}

fn read_selected_image(path: &Path) -> Result<ClipboardImagePayload, ImageAssetError> {
    let extension =
        ImageFileTypes::extension(path).ok_or_else(|| ImageAssetError::UnsupportedFile {
            path: path.to_owned(),
        })?;
    let bytes = std::fs::read(path).map_err(|error| image_asset_io::io(path, error))?;
    Ok(ClipboardImagePayload {
        bytes: bytes.into(),
        extension,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn only_configured_writable_file_hosts_can_open_the_picker() -> TestResult {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("text.md");
        std::fs::write(&path, "example")?;
        let writable = FunctionalEditorHost::with_file(&path, false)?;
        assert!(!writable.shared().borrow().can_pick_image_file());
        let writable = writable.with_native_image_file_picker();
        assert!(writable.shared().borrow().can_pick_image_file());
        let readonly =
            FunctionalEditorHost::with_file(&path, true)?.with_native_image_file_picker();
        let memory =
            FunctionalEditorHost::with_document("example", false)?.with_native_image_file_picker();
        for host in [readonly, memory] {
            let shared = host.shared();
            let mut state = shared.borrow_mut();
            assert!(!state.can_pick_image_file());
            assert!(matches!(
                state.ingest_selected_image_file(),
                Err(HostError::UnsupportedEvent)
            ));
        }
        Ok(())
    }

    #[test]
    fn selected_file_retains_its_bytes_and_checks_the_extension() -> TestResult {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("selected.JPG");
        let source = include_bytes!("../image_clipboard/fixtures/colors.jpg");
        std::fs::write(&path, source)?;
        let payload = read_selected_image(&path)?;
        assert_eq!(payload.extension, "jpg");
        assert_eq!(&*payload.bytes, source);
        assert!(matches!(
            read_selected_image(&path.with_extension("txt")),
            Err(ImageAssetError::UnsupportedFile { .. })
        ));
        assert!(matches!(
            read_selected_image(&path.with_extension("png")),
            Err(ImageAssetError::Io { .. })
        ));
        Ok(())
    }
}
