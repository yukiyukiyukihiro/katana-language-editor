mod layers;
mod support;
mod text;

use crate::{KucRootBinding, KucRootBindingError, UnforwardedKucFrame};
use support::{Forwarder, draw, key, lease};

fn frame(
    context: &egui::Context,
    root: &mut KucRootBinding,
) -> Result<UnforwardedKucFrame, String> {
    draw(context, root, vec![key()])
}

#[test]
fn global_dispatches_once_after_context() -> Result<(), String> {
    let context = egui::Context::default();
    let mut root = KucRootBinding::new(lease(1)?).map_err(|e| format!("root: {e:?}"))?;
    drop(draw(&context, &mut root, Vec::new())?);
    let pending = frame(&context, &mut root)?;
    assert_eq!(
        pending.before_input_observation().phase(),
        katana_ui_core::egui::text_command_surface::KucUiSelectionPhase::BeforeInput
    );
    let before_frame = pending.before_input_observation().frame_number();
    let mut forwarder = Forwarder::default();
    let (before, closed, receipt) = root
        .forward_observed_unforwarded(pending, &mut forwarder)
        .map_err(|e| format!("forward: {e:?}"))?
        .into_parts();
    assert_eq!(before_frame, before.frame_number());
    assert_eq!(
        before_frame,
        closed.ui_selection_after_input().frame_number()
    );
    assert!(receipt.consumed_once());
    assert_global_dispatch(forwarder)
}

fn assert_global_dispatch(mut forwarder: Forwarder) -> Result<(), String> {
    let mut dispatcher = support::Dispatcher::default();
    forwarder
        .0
        .take()
        .ok_or("missing transport")?
        .dispatch_once(&mut dispatcher)
        .map_err(|e| format!("dispatch: {e:?}"))?;
    assert_eq!(dispatcher.global, vec![support::target()]);
    Ok(())
}

#[test]
fn global_before_context_end_is_rejected() -> Result<(), String> {
    let context = egui::Context::default();
    let mut root = KucRootBinding::new(lease(1)?).map_err(|e| format!("root: {e:?}"))?;
    drop(draw(&context, &mut root, Vec::new())?);
    let mut forwarder = Forwarder::default();
    let (rejected, output) = support::run(&context, vec![key()], |ui| {
        let pending = root
            .show_current_unforwarded(ui)
            .map_err(|e| format!("frame: {e:?}"))?;
        Ok(matches!(
            root.forward_unforwarded(pending, &mut forwarder),
            Err(KucRootBindingError::Forward(_))
        ))
    })?;
    output.drop_without_applying_deltas();
    assert!(rejected.iter().all(|value| *value));
    assert!(forwarder.0.is_none());
    Ok(())
}

#[test]
fn foreign_newer_and_synchronized_frames_are_rejected() -> Result<(), String> {
    let context = egui::Context::default();
    let mut root = KucRootBinding::new(lease(1)?).map_err(|e| format!("root: {e:?}"))?;
    let mut other = KucRootBinding::new(lease(1)?).map_err(|e| format!("root: {e:?}"))?;
    let mut forwarder = Forwarder::default();
    let foreign = frame(&context, &mut other)?;
    assert!(root.forward_unforwarded(foreign, &mut forwarder).is_err());
    let stale = frame(&context, &mut root)?;
    drop(draw(&context, &mut root, Vec::new())?);
    assert!(root.forward_unforwarded(stale, &mut forwarder).is_err());
    let stale = frame(&context, &mut root)?;
    root.synchronize_projection(lease(2)?)
        .map_err(|e| format!("sync: {e:?}"))?;
    assert!(root.forward_unforwarded(stale, &mut forwarder).is_err());
    assert!(forwarder.0.is_none());
    Ok(())
}

#[test]
fn dropped_frame_or_original_root_never_forwards() -> Result<(), String> {
    let context = egui::Context::default();
    let mut root = KucRootBinding::new(lease(1)?).map_err(|e| format!("root: {e:?}"))?;
    drop(frame(&context, &mut root)?);
    let pending = frame(&context, &mut root)?;
    drop(root);
    let mut other = KucRootBinding::new(lease(1)?).map_err(|e| format!("root: {e:?}"))?;
    let mut forwarder = Forwarder::default();
    assert!(other.forward_unforwarded(pending, &mut forwarder).is_err());
    assert!(forwarder.0.is_none());
    Ok(())
}

#[test]
fn discarded_global_pass_is_rejected() -> Result<(), String> {
    let context = egui::Context::default();
    let mut root = KucRootBinding::new(lease(1)?).map_err(|e| format!("root: {e:?}"))?;
    drop(draw(&context, &mut root, Vec::new())?);
    let mut first = true;
    let (frames, output) = support::run(&context, vec![key()], |ui| {
        let pending = root
            .show_current_unforwarded(ui)
            .map_err(|e| format!("frame: {e:?}"))?;
        if first {
            ui.ctx().request_discard("test discard");
            first = false;
        }
        Ok(pending)
    })?;
    output.drop_without_applying_deltas();
    assert!(frames.len() >= 2);
    let discarded = frames.into_iter().next().ok_or("missing discarded frame")?;
    let mut forwarder = Forwarder::default();
    assert!(root.forward_unforwarded(discarded, &mut forwarder).is_err());
    assert!(forwarder.0.is_none());
    Ok(())
}

#[test]
fn stale_lease_keeps_synchronize_error() -> Result<(), String> {
    let mut root = KucRootBinding::new(lease(2)?).map_err(|e| format!("root: {e:?}"))?;
    assert!(matches!(
        root.synchronize_projection(lease(1)?),
        Err(KucRootBindingError::Synchronize(_))
    ));
    Ok(())
}

#[test]
fn forwarder_error_is_preserved() -> Result<(), String> {
    use katana_ui_core::egui::text_command_surface::{
        EguiTextCommandSurfaceRootEventBatchForwardError, EguiTextCommandSurfaceRootEventTransport,
        KucRootEventBatchForwarder,
    };
    struct FailingForwarder;
    impl KucRootEventBatchForwarder for FailingForwarder {
        type Error = &'static str;
        fn forward_root_event_batch(
            &mut self,
            _: EguiTextCommandSurfaceRootEventTransport,
        ) -> Result<(), Self::Error> {
            Err("transport failed")
        }
    }
    let context = egui::Context::default();
    let mut root = KucRootBinding::new(lease(1)?).map_err(|e| format!("root: {e:?}"))?;
    drop(draw(&context, &mut root, Vec::new())?);
    let pending = frame(&context, &mut root)?;
    assert!(matches!(
        root.forward_unforwarded(pending, &mut FailingForwarder),
        Err(KucRootBindingError::Forward(
            EguiTextCommandSurfaceRootEventBatchForwardError::Forwarder("transport failed")
        ))
    ));
    Ok(())
}

#[test]
fn capsule_has_one_private_frame_field_and_no_clone_derive() -> Result<(), String> {
    let file = syn::parse_file(include_str!("kuc_root_binding/unforwarded.rs"))
        .map_err(|e| format!("source: {e}"))?;
    let item = file
        .items
        .iter()
        .find_map(|item| match item {
            syn::Item::Struct(item) if item.ident == "UnforwardedKucFrame" => Some(item),
            _ => None,
        })
        .ok_or("missing capsule")?;
    let syn::Fields::Named(fields) = &item.fields else {
        return Err("expected named fields".into());
    };
    assert_eq!(fields.named.len(), 1);
    assert!(matches!(&fields.named[0].vis, syn::Visibility::Inherited));
    assert!(!item.attrs.iter().any(|attr| attr.path().is_ident("derive")));
    Ok(())
}
