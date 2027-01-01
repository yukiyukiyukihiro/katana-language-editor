use super::super::support::{self, Forwarder};
use crate::{EguiTextCommandSurfaceEditor, HostProjectionBinding, HostProjectionProvider};
use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease;
use std::fmt::Debug;

pub(super) fn draw_without_input<T, E: Debug>(
    context: &egui::Context,
    mut draw: impl FnMut(&mut egui::Ui) -> Result<T, E>,
) -> Result<(), String> {
    let (frames, output) = support::run(context, Vec::new(), |ui| {
        draw(ui).map_err(|e| format!("frame: {e:?}"))
    })?;
    drop(frames);
    output.drop_without_applying_deltas();
    Ok(())
}

pub(super) fn draw_with_key<T, E: Debug>(
    context: &egui::Context,
    mut draw: impl FnMut(&mut egui::Ui) -> Result<T, E>,
) -> Result<Vec<T>, String> {
    let (frames, output) = support::run(context, vec![support::key()], |ui| {
        draw(ui).map_err(|e| format!("frame: {e:?}"))
    })?;
    output.drop_without_applying_deltas();
    Ok(frames)
}

fn dispatch_and_assert<T>(
    mut frames: Vec<T>,
    mut forward: impl FnMut(T, &mut Forwarder) -> Result<(), String>,
) -> Result<(), String> {
    let mut forwarder = Forwarder::default();
    forward(frames.pop().ok_or("frame")?, &mut forwarder)?;
    let mut dispatcher = support::Dispatcher::default();
    forwarder
        .0
        .take()
        .ok_or("transport")?
        .dispatch_once(&mut dispatcher)
        .map_err(|e| format!("dispatch: {e:?}"))?;
    assert_eq!(dispatcher.global, vec![support::target()]);
    Ok(())
}

pub(super) fn forward_provider_frame<Provider>(
    frames: Vec<crate::UnforwardedKucFrame>,
    binding: &mut HostProjectionBinding<Provider>,
) -> Result<(), String>
where
    Provider: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>,
    Provider::Error: Debug,
{
    dispatch_and_assert(frames, |frame, forwarder| {
        binding
            .forward_unforwarded(frame, forwarder)
            .map(|_| ())
            .map_err(|e| format!("forward: {e:?}"))
    })
}

pub(super) fn forward_editor_frame<Provider>(
    frames: Vec<crate::UnforwardedKucFrame>,
    editor: &mut EguiTextCommandSurfaceEditor<Provider>,
) -> Result<(), String>
where
    Provider: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>,
    Provider::Error: Debug,
{
    dispatch_and_assert(frames, |frame, forwarder| {
        editor
            .forward_unforwarded(frame, forwarder)
            .map(|_| ())
            .map_err(|e| format!("forward: {e:?}"))
    })
}
