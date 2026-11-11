use egui::{Context, FullOutput, RawInput, Rect};
use katana_language_editor_egui::{KucRootBinding, KucRootBindingReceipt};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRootFrame, KucInteractionLocator,
};
use kle_storybook_host::LeaseProvider;

use super::events::Forwarder;

pub(super) struct RenderedFrame {
    pub(super) output: FullOutput,
    pub(super) result: Result<(), String>,
    pub(super) passes: usize,
    pub(super) clip: Rect,
    pub(super) panel: Rect,
    pub(super) receipts: Vec<KucRootBindingReceipt>,
}

struct Renderer {
    first_error: Option<String>,
    last_frame: Option<EguiTextCommandSurfaceHostRootFrame>,
    passes: usize,
    clip: Rect,
    panel: Rect,
    receipts: Vec<KucRootBindingReceipt>,
    force_relayout: bool,
}

pub(super) fn render(
    context: &Context,
    binding: &mut KucRootBinding,
    forwarder: &mut Forwarder,
    provider: &mut LeaseProvider,
    raw: RawInput,
    force_relayout: bool,
    callback: impl FnOnce(&KucInteractionLocator),
) -> RenderedFrame {
    let mut renderer = Renderer::new(force_relayout);
    let mut output = context.run_ui(raw, |ctx| renderer.show(ctx, binding, forwarder, provider));
    output.textures_delta.clear();
    renderer.finish(output, callback)
}

impl Renderer {
    fn new(force_relayout: bool) -> Self {
        Self {
            first_error: None,
            last_frame: None,
            passes: 0,
            clip: Rect::NOTHING,
            panel: Rect::NOTHING,
            receipts: Vec::new(),
            force_relayout,
        }
    }

    fn show(
        &mut self,
        ui: &mut egui::Ui,
        binding: &mut KucRootBinding,
        forwarder: &mut Forwarder,
        provider: &mut LeaseProvider,
    ) {
        self.passes += 1;
        self.last_frame = None;
        egui::CentralPanel::default().show(ui, |ui| {
            self.clip = ui.clip_rect();
            self.panel = ui.max_rect();
            self.show_root(ui, binding, forwarder, provider);
        });
        if self.force_relayout && self.passes == 1 {
            ui.ctx()
                .request_discard("functional editor forced relayout regression");
        }
    }

    fn show_root(
        &mut self,
        ui: &mut egui::Ui,
        binding: &mut KucRootBinding,
        forwarder: &mut Forwarder,
        provider: &mut LeaseProvider,
    ) {
        let lease = match provider.advance_revision() {
            Ok(lease) => lease,
            Err(error) => {
                self.remember_error(format!("KUC lease failed: {error}"));
                return;
            }
        };
        match binding.show_with_closed_frame(lease, ui, forwarder) {
            Ok((frame, receipt)) => {
                let consumed_once = receipt.consumed_once();
                self.receipts.push(receipt);
                self.last_frame = Some(frame);
                if !consumed_once {
                    self.remember_error("KUC frame receipt was not consumed exactly once".into());
                }
            }
            Err(error) => self.remember_error(format!("KUC frame failed: {error:?}")),
        }
    }

    fn remember_error(&mut self, error: String) {
        if self.first_error.is_none() {
            self.first_error = Some(error);
        }
    }

    fn finish(
        mut self,
        output: FullOutput,
        callback: impl FnOnce(&KucInteractionLocator),
    ) -> RenderedFrame {
        let result = match (self.first_error.take(), self.last_frame.as_ref()) {
            (Some(error), _) => Err(error),
            (None, None) => Err("KUC root was not rendered in the final pass".into()),
            (None, Some(frame)) => {
                callback(frame.interaction_locator());
                Ok(())
            }
        };
        RenderedFrame {
            output,
            result,
            passes: self.passes,
            clip: self.clip,
            panel: self.panel,
            receipts: self.receipts,
        }
    }
}
