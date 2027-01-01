#[cfg(feature = "storybook-artifacts")]
use katana_ui_core::egui::OpaqueRootArtifactReceiptError;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceRootEventBatchForwardError, EguiTextCommandSurfaceRootFactoryError,
};

#[derive(Debug)]
pub enum KucRootBindingFactoryError {
    Factory(EguiTextCommandSurfaceRootFactoryError),
}

impl From<EguiTextCommandSurfaceRootFactoryError> for KucRootBindingFactoryError {
    fn from(value: EguiTextCommandSurfaceRootFactoryError) -> Self {
        Self::Factory(value)
    }
}

#[derive(Debug)]
pub enum KucRootBindingError<ForwarderError> {
    Synchronize(EguiTextCommandSurfaceRootFactoryError),
    Render(EguiTextCommandSurfaceRootFactoryError),
    #[cfg(feature = "storybook-artifacts")]
    Artifact(OpaqueRootArtifactReceiptError),
    Forward(EguiTextCommandSurfaceRootEventBatchForwardError<ForwarderError>),
}
