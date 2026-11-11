#![cfg(test)]

use super::{Scenario, TestResult, drive, unique_center};
use katana_language_editor::HostProjectionProvider;

#[path = "root_drag/checks.rs"]
mod checks;
#[path = "root_drag/collapsed.rs"]
mod collapsed;
#[path = "root_drag/group_transfer.rs"]
mod group_transfer;
#[path = "root_drag/multipass.rs"]
mod multipass;
#[path = "root_drag/pinned.rs"]
mod pinned;
#[path = "root_drag/same_slot_noop.rs"]
mod same_slot_noop;
#[path = "root_drag/same_slot_ungroup.rs"]
mod same_slot_ungroup;
#[path = "root_drag/snapshot.rs"]
mod snapshot;
#[path = "root_drag/virtual_tabs.rs"]
mod virtual_tabs;

use checks::Checks;

/* WHY: KUC公開nearest-drop契約のEnd入力と同じ余白で末尾へ操作する。 */
const END_INPUT_MARGIN: f32 = 24.0;
const CENTER_DIVISOR: f64 = 2.0;

#[test]
fn public_root_drag_reorders_once_and_persists_without_editing_documents() -> TestResult {
    let mut scenario = Scenario::new()?;
    let before = Checks::capture(&scenario)?;
    InputDriver::drag_to_end(&mut scenario)?;
    before.queued(&scenario)?;
    Checks::apply(&mut scenario)?;
    before.applied(&scenario)?;
    let applied = Checks::capture(&scenario)?;
    Checks::no_update(&mut scenario)?;
    InputDriver::synchronize_and_repaint(&mut scenario)?;
    Checks::no_update(&mut scenario)?;
    applied.unchanged(&scenario)
}

struct InputDriver;

impl InputDriver {
    fn drag_to_end(scenario: &mut Scenario) -> TestResult {
        let end = Self::start(scenario, None)?;
        Self::primary_pointer(scenario, end, false)
    }

    fn start(scenario: &mut Scenario, pulse: Option<&multipass::Pulse>) -> TestResult<egui::Pos2> {
        Self::start_named(scenario, "a.md", pulse)
    }

    fn start_named(
        scenario: &mut Scenario,
        label: &str,
        pulse: Option<&multipass::Pulse>,
    ) -> TestResult<egui::Pos2> {
        let initial = drive(&scenario.context, &mut scenario.root, Vec::new())?;
        let source = unique_center(&initial, label, egui::accesskit::Role::Label)?;
        let end = Self::end_point(&initial)?;
        Self::move_to(scenario, source, end, pulse)?;
        Ok(end)
    }

    fn move_to(
        scenario: &mut Scenario,
        source: egui::Pos2,
        end: egui::Pos2,
        pulse: Option<&multipass::Pulse>,
    ) -> TestResult {
        drive(
            &scenario.context,
            &mut scenario.root,
            vec![egui::Event::PointerMoved(source)],
        )?;
        Self::primary_pointer(scenario, source, true)?;
        if let Some(pulse) = pulse {
            pulse.arm();
        }
        let output = drive(
            &scenario.context,
            &mut scenario.root,
            vec![egui::Event::PointerMoved(end)],
        )?;
        if let Some(pulse) = pulse {
            pulse.verify(&output)?;
        }
        Ok(())
    }

    fn primary_pointer(scenario: &mut Scenario, pos: egui::Pos2, pressed: bool) -> TestResult {
        drive(
            &scenario.context,
            &mut scenario.root,
            vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            }],
        )?;
        Ok(())
    }

    fn end_point(output: &egui::FullOutput) -> TestResult<egui::Pos2> {
        let bounds = Self::label_bounds(Self::tree(output)?, "b.md")?;
        Self::finite_bounds(bounds)?;
        Ok(egui::Pos2::new(
            bounds.x1 as f32 + END_INPUT_MARGIN,
            ((bounds.y0 + bounds.y1) / CENTER_DIVISOR) as f32,
        ))
    }

    fn tree(output: &egui::FullOutput) -> TestResult<&egui::accesskit::TreeUpdate> {
        output
            .platform_output
            .accesskit_update
            .as_ref()
            .ok_or_else(|| "missing AX tree".into())
    }

    fn label_bounds(
        tree: &egui::accesskit::TreeUpdate,
        label: &str,
    ) -> TestResult<egui::accesskit::Rect> {
        let mut matches = tree.nodes.iter().filter_map(|(_, node)| {
            (node.role() == egui::accesskit::Role::Button && node.label() == Some(label))
                .then(|| node.bounds())
                .flatten()
        });
        let bounds = matches.next().ok_or("missing label bounds")?;
        if matches.next().is_some() {
            return Err("label bounds must be unique".into());
        }
        Ok(bounds)
    }

    fn finite_bounds(bounds: egui::accesskit::Rect) -> TestResult {
        if ![bounds.x0, bounds.y0, bounds.x1, bounds.y1]
            .iter()
            .all(|value| value.is_finite())
            || bounds.x0 >= bounds.x1
            || bounds.y0 >= bounds.y1
        {
            return Err("invalid tab label bounds".into());
        }
        Ok(())
    }

    fn synchronize_and_repaint(scenario: &mut Scenario) -> TestResult {
        let lease = scenario
            .provider
            .synchronize_lease()
            .map_err(|error| format!("refresh: {error:?}"))?;
        scenario
            .root
            .synchronize_with_lease(lease)
            .map_err(|error| error.to_string())?;
        drive(&scenario.context, &mut scenario.root, Vec::new())?;
        Ok(())
    }
}
