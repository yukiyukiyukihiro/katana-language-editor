#![cfg(test)]

use super::{Fixture, TestResult, tab_receipts};
use crate::functional_cases::ORIGINAL;
use crate::functional_run::FunctionalRunState;
use evidence::{checked_saved_session_bytes, saved_session};
use kle_storybook_host::GroupLifecycleAction;
use serde_json::Value;

mod clear_active_media;
mod effect;
mod evidence;
mod expansion;
mod expansion_media;
mod group_transfer_media;

const FIXTURE_COLOR: &str = "#445566";
mod outside_active_media;

const LABEL: &str = "media-proof";
const INPUT: &str = "collapse-input";
const APPLIED: &str = "collapse-applied";
const SETTLED: &str = "collapse-settled";
const COLLAPSE_SCHEMA: &str = "kle.functional-deferred-tab-index.v2";

fn setup() -> TestResult<(Fixture, String, usize)> {
    let mut fixture = Fixture::new()?;
    let operation = fixture.owner.try_borrow_mut()?.create_group_and_open(
        LABEL.into(),
        FIXTURE_COLOR.into(),
        vec![fixture.root.join("second.md")],
    )?;
    operation.binding_epoch?;
    operation.outcome.dispatch.save_before_open?;
    let group = operation.outcome.group_id;
    fixture.host.input_events(Vec::new())?;
    let before = tab_receipts(&fixture.host);
    Ok((fixture, group, before))
}

fn assert_persisted(fixture: &Fixture, group: &str) -> TestResult {
    let owner = fixture.owner.try_borrow()?;
    assert!(owner.pending_group_popup_action().is_none());
    let groups = owner.view().groups.groups();
    assert_eq!(groups.iter().filter(|item| item.id == group).count(), 1);
    assert!(
        groups
            .iter()
            .find(|item| item.id == group)
            .ok_or("group missing")?
            .collapsed
    );
    assert_saved_group(fixture, group)
}

fn assert_saved_group(fixture: &Fixture, group: &str) -> TestResult {
    let json = saved_session(fixture)?;
    assert_eq!(
        json["active_path"],
        serde_json::to_value(fixture.root.join("document.md"))?
    );
    let persisted = json["groups"].as_array().ok_or("groups missing")?;
    assert_eq!(
        persisted.iter().filter(|item| item["id"] == group).count(),
        1
    );
    assert!(
        persisted
            .iter()
            .any(|item| item["id"] == group && item["collapsed"] == true)
    );
    assert_eq!(
        std::fs::read(fixture.root.join("document.md"))?,
        ORIGINAL.as_bytes()
    );
    Ok(())
}

fn assert_media(output: &std::path::Path, stage: &str) -> TestResult {
    let png = std::fs::read(output.join(format!("{stage}.png")))?;
    assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
    let forwarding: Value = serde_json::from_slice(&std::fs::read(
        output.join(format!("{stage}.forwarding.json")),
    )?)?;
    assert_eq!(forwarding["stage_id"], stage);
    assert_eq!(
        forwarding["pass_receipts"]
            .as_array()
            .ok_or("pass receipts missing")?
            .len(),
        1
    );
    Ok(())
}

fn header_position(fixture: &mut Fixture) -> TestResult<egui::Pos2> {
    let before = fixture
        .host
        .input_observed_frame(FunctionalRunState::input(), |_| Ok(()))?;
    let tree = before
        .accesskit
        .ok_or("group header frame has no AX tree")?;
    let nodes = tree
        .nodes
        .iter()
        .filter(|(_, node)| {
            node.role() == egui::accesskit::Role::Button && node.label() == Some(LABEL)
        })
        .collect::<Vec<_>>();
    let [(_, node)] = nodes.as_slice() else {
        return Err("expected exactly one group header".into());
    };
    let bounds = node.bounds().ok_or("group header has no bounds")?;
    let position = egui::pos2(
        ((bounds.x0 + bounds.x1) / 2.0) as f32,
        ((bounds.y0 + bounds.y1) / 2.0) as f32,
    );
    assert!(position.x.is_finite() && position.y.is_finite());
    Ok(position)
}

fn pointer_input(pos: egui::Pos2, pressed: bool) -> egui::RawInput {
    let mut input = FunctionalRunState::input();
    input.events = vec![
        egui::Event::PointerMoved(pos),
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        },
    ];
    input
}

fn click_and_write(
    fixture: &mut Fixture,
    output: &std::path::Path,
) -> TestResult<effect::FrameStamp> {
    let pos = header_position(fixture)?;
    fixture
        .host
        .input_frame(pointer_input(pos, true), |_| Ok(()))?;
    let click = fixture
        .host
        .input_observed_frame(pointer_input(pos, false), |_| Ok(()))?;
    let stamp = effect::FrameStamp::capture(&click)?;
    let receipt = click.write_artifact(&fixture.host, output, INPUT)?;
    assert_eq!(receipt.stage_id(), INPUT);
    assert_media(output, INPUT)?;
    Ok(stamp)
}

#[test]
fn collapse_click_media_and_settled_save_share_storybook_run() -> TestResult {
    let (mut fixture, group, before) = setup()?;
    let initial_bytes = checked_saved_session_bytes(&fixture)?;
    let initial: Value = serde_json::from_slice(&initial_bytes)?;
    let output = evidence::Output::new()?;
    let input = click_and_write(&mut fixture, output.path())?;
    assert_eq!(tab_receipts(&fixture.host), before + 1);
    assert_eq!(saved_session(&fixture)?, initial);
    assert_eq!(
        fixture.owner.try_borrow()?.pending_group_popup_action(),
        Some(&GroupLifecycleAction::ToggleCollapse { id: group.clone() })
    );
    let applied = write_idle_frame(&mut fixture, output.path(), APPLIED)?;
    assert_eq!(tab_receipts(&fixture.host), before + 2);
    assert_persisted(&fixture, &group)?;
    let settled = write_idle_frame(&mut fixture, output.path(), SETTLED)?;
    assert_eq!(tab_receipts(&fixture.host), before + 2);
    assert_persisted(&fixture, &group)?;
    evidence::assert_sequence(output.path(), &[INPUT, APPLIED, SETTLED])?;
    output.write_snapshots(&initial_bytes, &checked_saved_session_bytes(&fixture)?)?;
    effect::write(
        &fixture.host,
        output.path(),
        before,
        &group,
        (input, applied, settled),
    )?;
    output.write_deferred_index(&group, (INPUT, APPLIED, SETTLED), COLLAPSE_SCHEMA)
}

fn write_idle_frame(
    fixture: &mut Fixture,
    output: &std::path::Path,
    stage: &str,
) -> TestResult<effect::FrameStamp> {
    let observed = fixture
        .host
        .input_observed_frame(FunctionalRunState::input(), |_| Ok(()))?;
    let stamp = effect::FrameStamp::capture(&observed)?;
    let receipt = observed.write_artifact(&fixture.host, output, stage)?;
    assert_eq!(receipt.stage_id(), stage);
    assert_media(output, stage)?;
    Ok(stamp)
}
