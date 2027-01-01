use super::events::Forwarder;
use super::geometry::Geometry;
use egui::{Event, Pos2, RawInput, Rect, Vec2};
use katana_language_editor_egui::{KucRootBinding, KucRootBindingReceipt};
use kle_storybook_host::{FunctionalEditorHost, LeaseProvider};

const WIDTH: f32 = 960.0;
const HEIGHT: f32 = 720.0;

pub(super) struct Session {
    host: FunctionalEditorHost,
    provider: LeaseProvider,
    binding: KucRootBinding,
    context: egui::Context,
    pub(super) forwarder: Forwarder,
    last_frame_passes: usize,
    force_relayout: bool,
    last_frame_receipts: Vec<KucRootBindingReceipt>,
    pub(super) last_click_trace: Vec<String>,
    pub(super) geometry: Geometry,
}

impl Session {
    pub(super) fn new(text: &str, read_only: bool) -> Result<Self, String> {
        let host = FunctionalEditorHost::with_document(text, read_only)
            .map_err(|error| error.to_string())?;
        Self::with_host(host)
    }

    pub(super) fn with_host(host: FunctionalEditorHost) -> Result<Self, String> {
        let mut provider = LeaseProvider::new(host.clone());
        let binding = provider.binding().map_err(|error| error.to_string())?;
        let context = egui::Context::default();
        context.enable_accesskit();
        Ok(Self {
            host,
            provider,
            binding,
            context,
            forwarder: Forwarder::default(),
            last_frame_passes: 0,
            force_relayout: false,
            last_frame_receipts: Vec::new(),
            last_click_trace: Vec::new(),
            geometry: Geometry::default(),
        })
    }

    pub(super) fn state(&self) -> kle_storybook_host::DocumentState {
        self.host.state()
    }

    pub(super) fn search_event_count(&self) -> usize {
        self.forwarder.search_events
    }

    pub(super) fn last_frame_events(&self) -> &[String] {
        &self.forwarder.last_frame
    }

    pub(super) fn last_frame_passes(&self) -> usize {
        self.last_frame_passes
    }

    pub(super) fn force_relayout(&mut self, enabled: bool) {
        self.force_relayout = enabled;
    }

    pub(super) fn last_frame_receipts(&self) -> &[KucRootBindingReceipt] {
        &self.last_frame_receipts
    }

    pub(super) fn last_click_trace(&self) -> &[String] {
        &self.last_click_trace
    }

    pub(super) fn accesskit_focus(&self) -> Option<(egui::accesskit::Role, Option<&str>)> {
        self.geometry.focused()
    }

    pub(super) fn frame(
        &mut self,
        raw: RawInput,
        callback: impl FnOnce(&katana_ui_core::egui::text_command_surface::KucInteractionLocator),
    ) -> Result<egui::FullOutput, String> {
        self.forwarder.start_frame();
        let force_relayout = std::mem::take(&mut self.force_relayout);
        let frame = super::frame::render(
            &self.context,
            &mut self.binding,
            &mut self.forwarder,
            &mut self.provider,
            raw,
            force_relayout,
            callback,
        );
        self.record_frame(frame)
    }

    fn record_frame(
        &mut self,
        mut frame: super::frame::RenderedFrame,
    ) -> Result<egui::FullOutput, String> {
        self.last_frame_passes = frame.passes;
        self.last_frame_receipts = frame.receipts;
        if let Err(error) = frame.result {
            return Err(format!(
                "{error}; host effect error: {:?}; frame events: {:?}",
                self.host.last_effect_error(),
                self.forwarder.last_frame,
            ));
        }
        self.geometry
            .update(&frame.output, frame.clip, frame.panel)?;
        frame.output.textures_delta.clear();
        if let Some(error) = self.host.last_effect_error() {
            return Err(format!("host effect rejected: {error}"));
        }
        Ok(frame.output)
    }

    pub(super) fn assert_accesskit_text(&mut self, expected: &str) -> Result<(), String> {
        self.frame(input(Vec::new()), |_| {})?;
        self.accessibility().assert_text(expected)
    }

    pub(super) fn assert_accesskit_text_and_status(
        &mut self,
        expected_text: &str,
        expected_status: &str,
    ) -> Result<(), String> {
        self.frame(input(Vec::new()), |_| {})?;
        self.accessibility().assert_text(expected_text)?;
        self.accessibility().assert_status(expected_status)
    }

    pub(super) fn accessibility(&self) -> &super::accessibility::Accessibility {
        self.geometry.accessibility()
    }
}

pub(super) fn input(events: Vec<Event>) -> RawInput {
    RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(WIDTH, HEIGHT))),
        events,
        ..RawInput::default()
    }
}
