#![cfg(test)]

use super::{Checks, InputDriver, Scenario, TestResult, drive};
use crate::workspace_owner::tests::fixture::Fixture;
use crate::{TextTabGroup, TextTabGroups, WorkspaceTabOutcome};
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn public_root_drag_same_group_same_slot_is_a_noop() -> TestResult {
    let mut scenario = grouped_scenario()?;
    let times = persistence_times(&scenario)?;
    let before = Checks::capture(&scenario)?;
    assert_drag_preserves_ax(&mut scenario)?;

    let outcomes = scenario.log.drain();
    assert!(
        matches!(
            outcomes.as_slice(),
            [
                WorkspaceTabOutcome::DragStarted,
                WorkspaceTabOutcome::Unchanged
            ]
        ),
        "expected drag start followed by the same-slot no-op, got {outcomes:?}"
    );
    before.unchanged(&scenario)?;
    assert_times_unchanged(&times)?;
    assert!(!scenario.provider.advance_workspace_update()?);
    assert!(scenario.log.drain().is_empty());
    before.unchanged(&scenario)?;
    assert_times_unchanged(&times)
}

fn assert_drag_preserves_ax(scenario: &mut Scenario) -> TestResult {
    let initial = drive(&scenario.context, &mut scenario.root, Vec::new())?;
    let (source, same_slot) = positions(&initial)?;
    let final_frame = drag_back_to_slot(scenario, source, same_slot)?;
    assert_eq!(
        InputDriver::tree(&final_frame)?.nodes,
        InputDriver::tree(&initial)?.nodes,
        "same-slot drop changed retained AX"
    );
    Ok(())
}

type FileTime = (std::path::PathBuf, Option<std::time::SystemTime>);

fn persistence_times(scenario: &Scenario) -> TestResult<Vec<FileTime>> {
    let root = scenario.path.parent().ok_or("fixture root missing")?;
    let session = scenario
        .owner
        .borrow()
        .context
        .store
        .workspace_state_path(root)?;
    let sentinel = UNIX_EPOCH + Duration::from_secs(1_000_000_000);
    [
        root.join("settings.json"),
        root.join("global.json"),
        session,
    ]
    .into_iter()
    .map(|path| {
        let modified = if modified_time(&path)?.is_some() {
            Some(preserve_modified_time(&path, sentinel)?)
        } else {
            None
        };
        Ok((path, modified))
    })
    .collect()
}

fn assert_times_unchanged(times: &[FileTime]) -> TestResult {
    for (path, modified) in times {
        assert_eq!(
            modified_time(path)?,
            *modified,
            "unexpected write: {path:?}"
        );
    }
    Ok(())
}

fn modified_time(path: &std::path::Path) -> TestResult<Option<std::time::SystemTime>> {
    match std::fs::metadata(path) {
        Ok(metadata) => Ok(Some(metadata.modified()?)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

fn preserve_modified_time(
    path: &std::path::Path,
    timestamp: std::time::SystemTime,
) -> TestResult<std::time::SystemTime> {
    let file = std::fs::OpenOptions::new().write(true).open(path)?;
    file.set_times(std::fs::FileTimes::new().set_modified(timestamp))?;
    let modified = std::fs::metadata(path)?.modified()?;
    assert_eq!(
        modified, timestamp,
        "filesystem did not preserve sentinel timestamp"
    );
    Ok(modified)
}

fn grouped_scenario() -> TestResult<Scenario> {
    let mut fixture = Fixture::new(Some(0), false)?;
    let members = [0, 1, 2]
        .map(|index| fixture.paths[index].to_string_lossy().into_owned())
        .to_vec();
    fixture.owner.context.groups = TextTabGroups::new(vec![TextTabGroup {
        id: "same-slot".into(),
        name: "Same slot".into(),
        color_hex: "#112233".into(),
        collapsed: false,
        members,
    }]);
    Scenario::from_fixture(fixture)
}

fn positions(initial: &egui::FullOutput) -> TestResult<(egui::Pos2, egui::Pos2)> {
    let tree = InputDriver::tree(initial)?;
    let left = InputDriver::label_bounds(tree, "missing.md")?;
    let right = InputDriver::label_bounds(tree, "b.md")?;
    let source = egui::Pos2::new(
        ((right.x0 + right.x1) / 2.0) as f32,
        ((right.y0 + right.y1) / 2.0) as f32,
    );
    let same_slot = egui::Pos2::new(
        ((left.x1 + right.x0) / 2.0) as f32,
        ((left.y0 + left.y1) / 2.0) as f32,
    );
    Ok((source, same_slot))
}

fn drag_back_to_slot(
    scenario: &mut Scenario,
    source: egui::Pos2,
    same_slot: egui::Pos2,
) -> TestResult<egui::FullOutput> {
    drive(
        &scenario.context,
        &mut scenario.root,
        vec![egui::Event::PointerMoved(source)],
    )?;
    InputDriver::primary_pointer(scenario, source, true)?;
    let mut drag_point = source;
    drag_point.x += 40.0;
    drive(
        &scenario.context,
        &mut scenario.root,
        vec![egui::Event::PointerMoved(drag_point)],
    )?;
    drive(
        &scenario.context,
        &mut scenario.root,
        vec![egui::Event::PointerMoved(same_slot)],
    )?;
    release_at(scenario, same_slot)
}

fn release_at(scenario: &mut Scenario, same_slot: egui::Pos2) -> TestResult<egui::FullOutput> {
    drive(
        &scenario.context,
        &mut scenario.root,
        vec![egui::Event::PointerButton {
            pos: same_slot,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    )
}
