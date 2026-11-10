use crate::{
    host::{FunctionalEditorHost, HostError},
    projection::LeaseFactory,
};
use katana_language_editor::{HostProjectionProvider, HostProjectionProviderError};
use katana_language_editor_egui::{EguiTextCommandSurfaceEditor, KucRootBinding};
use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease;
use std::convert::Infallible;

#[derive(Clone)]
pub struct LeaseProvider {
    host: FunctionalEditorHost,
}

impl LeaseProvider {
    pub fn new(host: FunctionalEditorHost) -> Self {
        Self { host }
    }
    pub fn host(&self) -> &FunctionalEditorHost {
        &self.host
    }
    pub fn binding(&mut self) -> Result<KucRootBinding, HostError> {
        let lease = self.retain_lease().map_err(Self::provider_error)?;
        KucRootBinding::new(lease).map_err(|error| HostError::Binding(format!("{error:?}")))
    }
    pub fn editor(
        &mut self,
    ) -> Result<
        EguiTextCommandSurfaceEditor<Self>,
        katana_language_editor_egui::EguiTextCommandSurfaceEditorError<HostError, Infallible>,
    > {
        EguiTextCommandSurfaceEditor::new(self.clone())
    }
    pub fn advance_revision(
        &mut self,
    ) -> Result<EguiTextCommandSurfaceHostProjectionLease, HostError> {
        self.synchronize_lease().map_err(Self::provider_error)
    }
    fn provider_error(error: HostProjectionProviderError<HostError>) -> HostError {
        match error {
            HostProjectionProviderError::Provider(error) => error,
            HostProjectionProviderError::DuplicateHostProjection => HostError::DuplicateProjection,
            HostProjectionProviderError::MissingHostProjection => HostError::MissingProjection,
            HostProjectionProviderError::StaleHostProjection => HostError::StaleProjection,
        }
    }
    fn issue(&mut self) -> Result<EguiTextCommandSurfaceHostProjectionLease, HostError> {
        let revision = self.host.allocate_projection_revision()?;
        LeaseFactory::new(&self.host).issue(revision)
    }
}

impl HostProjectionProvider for LeaseProvider {
    type Lease = EguiTextCommandSurfaceHostProjectionLease;
    type Error = HostError;
    fn retain_lease(&mut self) -> Result<Self::Lease, HostProjectionProviderError<Self::Error>> {
        self.issue().map_err(HostProjectionProviderError::Provider)
    }
    fn synchronize_lease(
        &mut self,
    ) -> Result<Self::Lease, HostProjectionProviderError<Self::Error>> {
        self.issue().map_err(HostProjectionProviderError::Provider)
    }
}
