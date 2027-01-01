#![cfg(test)]

use super::{TestResult, consumer};
use crate::host_types_runtime::host_workspace::{WorkspaceLifecycle, diagnostics::Disposition};
use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot;
#[path = "queued_group_real/followup.rs"]
mod followup;
#[path = "queued_group_real/frame.rs"]
mod frame;
#[path = "queued_group_real/positive_ungroup.rs"]
mod positive_ungroup;
use crate::test_support_frame_results as frame_results;
use frame::{center, create_group, forward_frame, retain_root, revoke};

const VIEWPORT_WIDTH: f32 = 1280.0;
const VIEWPORT_HEIGHT: f32 = 800.0;
const POPUP_READY_PASSES: usize = 6;

struct Scenario {
    workspace: WorkspaceLifecycle,
    root: EguiTextCommandSurfaceHostRoot,
    context: egui::Context,
    group: String,
}

impl Scenario {
    fn groups(&self) -> Vec<kle_storybook_host::TextTabGroup> {
        self.workspace
            .owner
            .borrow()
            .view()
            .groups
            .groups()
            .to_vec()
    }

    fn has_pending_group_action(&self) -> bool {
        self.workspace
            .owner
            .borrow()
            .pending_group_popup_action()
            .is_some()
    }

    fn document_paths(&self) -> Vec<std::path::PathBuf> {
        self.workspace
            .owner
            .borrow()
            .view()
            .documents
            .iter()
            .map(|document| document.path.clone())
            .collect()
    }

    fn new(path: &std::path::Path) -> TestResult<Self> {
        let mut workspace = WorkspaceLifecycle::demo(path)?;
        let group = create_group(&workspace)?;
        let _ = workspace.constructor_records();
        let root = retain_root(&workspace)?;
        let context = egui::Context::default();
        context.enable_accesskit();
        Ok(Self {
            workspace,
            root,
            context,
            group,
        })
    }

    fn frame(&mut self, events: Vec<egui::Event>) -> TestResult<egui::FullOutput> {
        let mut results = Vec::new();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(VIEWPORT_WIDTH, VIEWPORT_HEIGHT),
            )),
            events,
            ..Default::default()
        };
        let mut output = self.context.run_ui(input, |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                let result = self.root.show(ui).map_err(|e| format!("frame: {e:?}"));
                results.push(result.and_then(forward_frame));
            });
        });
        output.textures_delta.clear();
        frame_results::finish(results, output.platform_output.num_completed_passes)
            .map_err(|e| format!("{e}"))?;
        Ok(output)
    }

    fn click(
        &mut self,
        position: egui::Pos2,
        button: egui::PointerButton,
    ) -> TestResult<egui::FullOutput> {
        self.frame(vec![egui::Event::PointerMoved(position)])?;
        for pressed in [true, false] {
            let output = self.frame(vec![egui::Event::PointerButton {
                pos: position,
                button,
                pressed,
                modifiers: Default::default(),
            }])?;
            if !pressed {
                return Ok(output);
            }
        }
        Err("missing pointer release".into())
    }

    fn wait_control(
        &mut self,
        mut output: egui::FullOutput,
        label: &str,
    ) -> TestResult<egui::Pos2> {
        for _ in 0..POPUP_READY_PASSES {
            let Ok(point) = center(&output, label) else {
                output = self.frame(Vec::new())?;
                continue;
            };
            return Ok(point);
        }
        center(&output, label)
    }
}

#[test]
fn real_stale_group_flows_through_lifecycle_and_consumer_once() -> TestResult {
    let directory = tempfile::tempdir()?;
    let mut scenario = Scenario::new(directory.path())?;
    queue_ungroup(&mut scenario)?;
    let queued = scenario.workspace.effect_records(0);
    let groups = revoke(&scenario)?;
    check_delivery(&scenario, queued, groups)
}

fn queue_ungroup(scenario: &mut Scenario) -> TestResult {
    let output = scenario.frame(Vec::new())?;
    let header = center(&output, "Group")?;
    let popup = scenario.click(header, egui::PointerButton::Secondary)?;
    let ungroup = scenario.wait_control(popup, "Ungroup")?;
    scenario.click(ungroup, egui::PointerButton::Primary)?;
    assert!(scenario.has_pending_group_action());
    Ok(())
}

fn check_delivery(
    scenario: &Scenario,
    queued: Vec<crate::host_types_runtime::host_workspace::diagnostics::DiagnosticRecord>,
    groups: Vec<kle_storybook_host::TextTabGroup>,
) -> TestResult {
    let (records, result) = scenario.workspace.advance_ui_pass(&scenario.context);
    result?;
    let (_directory, mut consumer) = consumer()?;
    consumer.complete(queued, Ok(()))?;
    consumer.complete(records, Ok(()))?;
    let failure = consumer.latest_failure().ok_or("missing rejection")?;
    assert_eq!(failure.disposition, Disposition::KnownFailure);
    assert!(format!("{:?}", failure.record).contains("QueuedGroupProjectionChanged"));
    assert!(!scenario.has_pending_group_action());
    assert_eq!(scenario.groups(), groups);
    assert!(scenario.workspace.effect_records(0).is_empty());
    followup::verify(scenario, &mut consumer)
}
