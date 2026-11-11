use super::super::{render::PassResults, transport::Dispatch as EventDispatch};
use super::{Case, TestResult, setup::target};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRootFrame, KucOpaqueHostEffectBatch,
};

const SCREEN_WIDTH: f32 = 800.0;
const SCREEN_HEIGHT: f32 = 480.0;

pub(super) fn run(
    case: &mut Case,
    save: KucOpaqueHostEffectBatch,
    disk_before: &str,
) -> TestResult {
    let state = case.host.state();
    let mut passes = PassResults::default();
    let mut observations = Vec::new();
    let output = case.context.run_ui(raw_input(), |ui| {
        egui::CentralPanel::default().show(ui, |ui| {
            passes.record(case.root.show(ui));
            assert_eq!(case.host.state(), state);
            observations.push(std::fs::read_to_string(&case.path));
        });
    });
    let frame = passes.finish(output.platform_output.num_completed_passes)?;
    output.drop_without_applying_deltas();
    assert_disk_unchanged(observations, disk_before)?;
    forward(case, frame, save)
}

fn forward(
    case: &mut Case,
    frame: EguiTextCommandSurfaceHostRootFrame,
    save: KucOpaqueHostEffectBatch,
) -> TestResult {
    let mut dispatch = Dispatch::new(save);
    let receipt = case
        .root
        .forward_global_events_once(&frame, &mut dispatch.0)
        .map_err(|error| format!("{error:?}"))?;
    assert!(receipt.consumed_once());
    dispatch.assert_saved_before_text();
    Ok(())
}

fn raw_input() -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(SCREEN_WIDTH, SCREEN_HEIGHT),
        )),
        events: shortcut_and_text(),
        ..Default::default()
    }
}

fn shortcut_and_text() -> Vec<egui::Event> {
    vec![
        egui::Event::Key {
            key: egui::Key::F,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::ALT,
        },
        egui::Event::Text("X".into()),
    ]
}

fn assert_disk_unchanged(
    observations: Vec<std::io::Result<String>>,
    disk_before: &str,
) -> TestResult {
    for observation in observations {
        assert_eq!(observation?, disk_before);
    }
    Ok(())
}

struct Dispatch(EventDispatch);

impl Dispatch {
    fn new(save: KucOpaqueHostEffectBatch) -> Self {
        Self(EventDispatch {
            target: target(),
            save: Some(save),
            activations: 0,
            text_events: 0,
        })
    }
    fn assert_saved_before_text(&self) {
        assert_eq!(self.0.activations, 1);
        assert!(self.0.save.is_none());
        assert!(self.0.text_events > 0);
    }
}
