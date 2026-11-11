use super::{TestResult, dispatch::Delivery};
use diagnosis::Diagnosis;
use egui::{Context, Event, Key, Modifiers, Pos2, RawInput, Rect, Vec2};
use katana_language_editor::HostProjectionProvider;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceHostRootFrame,
    EguiTextCommandSurfaceRootFactory,
};
use kle_storybook_host::WorkspaceLeaseProvider;

#[path = "root/diagnosis.rs"]
mod diagnosis;

#[path = "../../test_support/frame_results.rs"]
mod frame_results;

#[path = "root/focus.rs"]
mod focus;

const SCREEN_WIDTH: f32 = 960.0;
const SCREEN_HEIGHT: f32 = 720.0;

pub(super) struct RootSession {
    pub root: EguiTextCommandSurfaceHostRoot,
    context: Context,
    pub delivery: Delivery,
    identity: Option<String>,
    focus_observation: focus::Observation,
    diagnosis: Diagnosis,
}

impl RootSession {
    pub fn new(provider: &mut WorkspaceLeaseProvider) -> TestResult<Self> {
        let lease = provider
            .retain_lease()
            .map_err(|error| format!("{error:?}"))?;
        let context = Context::default();
        context.enable_accesskit();
        Ok(Self {
            root: EguiTextCommandSurfaceRootFactory::new().retain_with_lease(lease)?,
            context,
            delivery: Delivery::default(),
            identity: None,
            focus_observation: focus::Observation::default(),
            diagnosis: Diagnosis::new()?,
        })
    }

    pub fn render(&mut self, raw: RawInput) -> TestResult<EguiTextCommandSurfaceHostRootFrame> {
        self.diagnosis.input(&raw)?;
        let mut frames = Vec::new();
        let output = self.context.run_ui(raw, |ui| {
            frames.push(
                egui::CentralPanel::default()
                    .show(ui, |ui| self.root.show(ui))
                    .inner,
            );
        });
        self.focus_observation = focus::Observation::from_output(&output);
        let completed = output.platform_output.num_completed_passes;
        let recorded = self.diagnosis.output(&output, frames.len());
        output.drop_without_applying_deltas();
        let frame = Diagnosis::rendered(frames, completed, recorded)?;
        let identity = frame.record().identity();
        match &self.identity {
            Some(expected) => assert_eq!(identity, expected),
            None => self.identity = Some(identity.to_owned()),
        }
        Ok(frame)
    }

    pub fn identity(&self) -> TestResult<&str> {
        self.identity
            .as_deref()
            .ok_or_else(|| "root not rendered".into())
    }

    pub fn queue(&mut self, events: Vec<Event>) -> TestResult<EguiTextCommandSurfaceHostRootFrame> {
        let frame = self.render(input(events))?;
        let start = self.delivery.text.len();
        let effects_before = self.delivery.effects.len();
        let forwarded: TestResult = frame
            .forward_events_once(&mut self.delivery)
            .map(|_| ())
            .map_err(|error| format!("{error:?}").into());
        let recorded = self.diagnosis.delivery(
            &self.delivery.text[start..],
            effects_before,
            self.delivery.effects.len(),
            &forwarded,
        );
        Diagnosis::finish(forwarded, recorded)?;
        Ok(frame)
    }

    pub fn send(&mut self, events: Vec<Event>) -> TestResult<usize> {
        self.queue(events)?;
        self.delivery.consume()
    }

    pub fn synchronize(&mut self, provider: &mut WorkspaceLeaseProvider) -> TestResult {
        let lease = provider
            .synchronize_lease()
            .map_err(|error| format!("{error:?}"))?;
        assert!(self.root.synchronize_with_lease(lease)?);
        Ok(())
    }
}

pub(super) fn input(events: Vec<Event>) -> RawInput {
    RawInput {
        screen_rect: Some(Rect::from_min_size(
            Pos2::ZERO,
            Vec2::new(SCREEN_WIDTH, SCREEN_HEIGHT),
        )),
        events,
        ..Default::default()
    }
}

pub(super) fn shift_left() -> Vec<Event> {
    [true, false]
        .map(|pressed| Event::Key {
            key: Key::ArrowLeft,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers {
                shift: true,
                ..Default::default()
            },
        })
        .to_vec()
}
