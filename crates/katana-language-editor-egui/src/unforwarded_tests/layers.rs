use super::support;
use crate::{
    EguiTextCommandSurfaceEditor, HostProjectionBinding, HostProjectionProvider,
    HostProjectionProviderError,
};
use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease;

mod helpers;

struct Provider(u64);
impl HostProjectionProvider for Provider {
    type Lease = EguiTextCommandSurfaceHostProjectionLease;
    type Error = String;
    fn retain_lease(&mut self) -> Result<Self::Lease, HostProjectionProviderError<Self::Error>> {
        support::lease(self.0).map_err(HostProjectionProviderError::Provider)
    }
    fn synchronize_lease(
        &mut self,
    ) -> Result<Self::Lease, HostProjectionProviderError<Self::Error>> {
        self.0 += 1;
        support::lease(self.0).map_err(HostProjectionProviderError::Provider)
    }
}

#[test]
fn provider_supports_separate_sync_draw_forward() -> Result<(), String> {
    let context = egui::Context::default();
    let mut binding =
        HostProjectionBinding::new(Provider(1)).map_err(|e| format!("binding: {e:?}"))?;
    binding
        .synchronize_projection()
        .map_err(|e| format!("sync: {e:?}"))?;
    helpers::draw_without_input(&context, |ui| binding.show_current_unforwarded(ui))?;
    let frames = helpers::draw_with_key(&context, |ui| binding.show_current_unforwarded(ui))?;
    helpers::forward_provider_frame(frames, &mut binding)?;
    Ok(())
}

#[test]
fn public_editor_supports_separate_sync_draw_forward() -> Result<(), String> {
    let context = egui::Context::default();
    let mut editor =
        EguiTextCommandSurfaceEditor::new(Provider(1)).map_err(|e| format!("editor: {e:?}"))?;
    editor
        .synchronize_projection()
        .map_err(|e| format!("sync: {e:?}"))?;
    helpers::draw_without_input(&context, |ui| editor.show_current_unforwarded(ui))?;
    let frames = helpers::draw_with_key(&context, |ui| editor.show_current_unforwarded(ui))?;
    helpers::forward_editor_frame(frames, &mut editor)?;
    Ok(())
}
