use crate::{FunctionalEditorHost, HostError};
use std::path::Path;

#[derive(Clone, Copy, Default)]
pub(super) enum TextHostFactory {
    #[default]
    Disabled,
    System,
}

impl TextHostFactory {
    pub(super) fn load(
        self,
        path: &Path,
        read_only: bool,
    ) -> Result<FunctionalEditorHost, HostError> {
        let host = FunctionalEditorHost::with_file(path, read_only)?;
        Ok(match self {
            Self::Disabled => host,
            Self::System => host.with_system_clipboard().with_native_image_file_picker(),
        })
    }
}
