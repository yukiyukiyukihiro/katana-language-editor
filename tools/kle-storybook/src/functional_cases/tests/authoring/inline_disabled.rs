use super::super::{CaseFixture, TestResult};
use crate::functional_cases::{ExpectedDocument, ORIGINAL};
use crate::functional_input::InputFailure;
use crate::functional_run::FunctionalRunState;
use crate::host_types::StorybookHost;
use crate::host_types_runtime::host_workspace::diagnostics::DiagnosticRecord;
use katana_ui_core::egui::text_command_surface::{
    KucInteractionActionClass, KucInteractionLocatorError, KucInteractionSelector,
};

#[test]
fn actual_context_inline_clicks_without_selection_emit_no_host_effect() -> TestResult {
    for (identity, label) in [
        ("bold", "Bold"),
        ("italic", "Italic"),
        ("strikethrough", "Strikethrough"),
        ("inline_code", "Inline code"),
    ] {
        let mut fixture = CaseFixture::new()?;
        fixture.host.prepare_input_case(&fixture.root)?;
        fixture.host.input_context_open()?;
        fixture
            .host
            .input_click("edit", KucInteractionActionClass::ContextMenuItem)?;
        let target = disabled_center(&mut fixture.host, identity, label)?;
        let before = host_effects(&fixture.host);
        click(&mut fixture.host, target)?;
        assert_eq!(host_effects(&fixture.host), before);
        fixture
            .host
            .expect_document(identity, &fixture.root, ExpectedDocument::INITIAL)?;
        fixture.host.expect_case_disk(&fixture.root, ORIGINAL)?;
        fixture.assert_owner()?;
    }
    Ok(())
}

fn disabled_center(
    host: &mut StorybookHost,
    identity: &'static str,
    label: &'static str,
) -> Result<egui::Pos2, Box<dyn std::error::Error>> {
    let frame = host.input_observed_frame(FunctionalRunState::input(), |locator| {
        assert!(matches!(
            locator.begin_click(KucInteractionSelector::new(
                identity,
                KucInteractionActionClass::ContextMenuItem,
            )),
            Err(KucInteractionLocatorError::Disabled)
        ));
        Ok(())
    })?;
    let tree = frame
        .accesskit
        .ok_or(InputFailure::Observation("context AccessKit tree missing"))?;
    center_in_tree(&tree, label)
}

fn center_in_tree(
    tree: &egui::accesskit::TreeUpdate,
    label: &str,
) -> Result<egui::Pos2, Box<dyn std::error::Error>> {
    let mut controls = tree
        .nodes
        .iter()
        .filter(|(_, node)| node.label() == Some(label) && node.is_disabled())
        .filter_map(|(_, node)| node.bounds());
    let bounds = controls
        .next()
        .ok_or("disabled context item has no AccessKit bounds")?;
    assert!(controls.next().is_none());
    Ok(egui::pos2(
        ((bounds.x0 + bounds.x1) / 2.0) as f32,
        ((bounds.y0 + bounds.y1) / 2.0) as f32,
    ))
}

fn click(host: &mut StorybookHost, target: egui::Pos2) -> Result<(), InputFailure> {
    for pressed in [true, false] {
        host.input_events(vec![
            egui::Event::PointerMoved(target),
            egui::Event::PointerButton {
                pos: target,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            },
        ])?;
    }
    Ok(())
}

fn host_effects(host: &StorybookHost) -> usize {
    host.diagnostics
        .delivered()
        .iter()
        .filter(|sample| matches!(sample.record, DiagnosticRecord::Effect { .. }))
        .count()
}
