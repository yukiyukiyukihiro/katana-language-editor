use super::scan_host_source;
use std::io;

const CANONICAL_TYPED_OS_INPUT: &str = r#"
#![cfg(test)]
fn drive() {
    let _ = egui::Key::ArrowLeft;
    let _ = egui::Event::Ime(egui::ImeEvent::Preedit {
        text: "かな".into(),
        active_range_chars: None,
    });
}
"#;

const PRESERVED_TEXT_AND_KEYBOARD_INPUTS: &str = r#"
#![cfg(test)]
fn drive() {
    let _ = egui::Key::A;
    let _ = egui::Key::Backspace;
    let _ = egui::Key::Escape;
    let _ = egui::Event::Text("name".into());
}
"#;

const TYPED_OS_INPUT_NEGATIVES: &[&str] = &[
    "fn production() { let _ = egui::Key::ArrowLeft; }",
    "fn production() { let _ = egui::Event::Ime(egui::ImeEvent::Preedit { text: \"かな\".into(), active_range_chars: None }); }",
    "#![cfg(test)]\nfn drive() { let _ = egui::Key::Enter; }",
    "#![cfg(test)]\nfn drive() { let _ = egui::Key::ArrowRight; }",
    "#![cfg(test)]\nfn drive() { let _ = egui::Event::Copy; }",
    "#![cfg(test)]\nfn drive() { let _ = egui::ImeEvent::UnknownCompletion; }",
    "#![cfg(test)]\nfn drive() { let _ = egui::ImeEvent::DeleteSurrounding { before_chars: 1, after_chars: 0 }; }",
    "#![cfg(test)]\nfn drive() { let _ = egui::ImeEvent::Enabled; }",
    "#![cfg(test)]\nfn drive() { let _ = egui::ImeEvent::Disabled; }",
    "#![cfg(test)]\nfn drive() { let _ = egui::ImeEvent::Unknown; }",
];

#[test]
fn strict_driver_accepts_canonical_typed_os_input() -> io::Result<()> {
    let (_, violations) = scan_host_source(CANONICAL_TYPED_OS_INPUT)?;
    assert!(
        violations.is_empty(),
        "canonical typed OS input rejected: {violations:?}"
    );
    Ok(())
}

#[test]
fn strict_driver_keeps_existing_text_and_keyboard_input_surface() -> io::Result<()> {
    let (_, violations) = scan_host_source(PRESERVED_TEXT_AND_KEYBOARD_INPUTS)?;
    assert!(
        violations.is_empty(),
        "existing text and keyboard input rejected: {violations:?}"
    );
    Ok(())
}

#[test]
fn strict_driver_rejects_noncanonical_typed_os_input() -> io::Result<()> {
    let (_, baseline) = scan_host_source(CANONICAL_TYPED_OS_INPUT)?;
    assert!(
        baseline.is_empty(),
        "invalid positive baseline: {baseline:?}"
    );
    for source in TYPED_OS_INPUT_NEGATIVES {
        let (_, violations) = scan_host_source(source)?;
        assert!(
            violations
                .iter()
                .any(|finding| finding.rule == "storybook-host-ui-duplication"),
            "noncanonical typed OS input accepted: {source}"
        );
    }
    Ok(())
}

#[test]
fn strict_driver_accepts_canonical_tree_observed_accesskit_click() -> io::Result<()> {
    let source = r#"
#![cfg(test)]
use egui::accesskit::{Action, ActionRequest, TreeId, TreeUpdate};
fn click(tree: &TreeUpdate) -> Option<egui::Event> {
    let observed_id = tree.nodes.first()?.0.clone();
    Some(egui::Event::AccessKitActionRequest(ActionRequest {
        target_tree: TreeId::ROOT,
        target_node: observed_id,
        action: Action::Click,
        data: None,
    }))
}
"#;
    let (_, violations) = scan_host_source(source)?;
    assert!(
        violations.is_empty(),
        "canonical driver rejected: {violations:?}"
    );
    Ok(())
}

#[test]
fn strict_driver_accepts_canonical_alias_accesskit_click() -> io::Result<()> {
    let source = r#"
#![cfg(test)]
use egui::accesskit::{Action as AxAction, ActionRequest as AxRequest, TreeId as AxTree, TreeUpdate as ObservedTree};
use egui::Event as InputEvent;
fn click(tree: &ObservedTree) -> Option<InputEvent> {
    let observed_id = tree.nodes.first()?.0.clone();
    Some(InputEvent::AccessKitActionRequest(AxRequest {
        target_tree: AxTree::ROOT,
        target_node: observed_id,
        action: AxAction::Click,
        data: None,
    }))
}
"#;
    let (_, violations) = scan_host_source(source)?;
    assert!(
        violations.is_empty(),
        "canonical aliases rejected: {violations:?}"
    );
    Ok(())
}

#[test]
fn strict_driver_rejects_noncanonical_accesskit_actions_and_ui_capabilities() -> io::Result<()> {
    for source in [
        "#![cfg(test)]\nuse egui::accesskit::Action; fn f() { let _ = Action::Focus; }",
        "#![cfg(test)]\nuse egui::accesskit::Action; fn f() { let _ = Action::UnknownAction; }",
        "#![cfg(test)]\nuse egui::accesskit::ActionRequest; fn f() { let _ = ActionRequest::new(); }",
        "#![cfg(test)]\nuse egui::accesskit::TreeId; fn f() { let _ = TreeId::new(); }",
        "#![cfg(test)]\nuse egui::accesskit::TreeId; fn f() { let _ = TreeId::OTHER; }",
        "#![cfg(test)]\nuse egui::Button as ActionRequest;",
        "#![cfg(test)]\nuse egui::Painter;",
        "#![cfg(test)]\nuse egui::widgets::Button;",
        "#![cfg(test)]\nuse epaint::Shape;",
        "#![cfg(test)]\nuse katana_ui_core::egui::OpaqueRootArtifactReceipt;",
        "#![cfg(test)]\nuse katana_language_editor_egui::egui::Painter as KucRootBindingReceipt;",
    ] {
        let (_, violations) = scan_host_source(source)?;
        assert!(
            violations
                .iter()
                .any(|finding| finding.rule == "storybook-host-ui-duplication"),
            "noncanonical API accepted: {source}"
        );
    }
    Ok(())
}

#[test]
fn strict_driver_allows_observing_the_real_adapter_receipt() -> io::Result<()> {
    let source = r#"
#![cfg(test)]
use katana_language_editor_egui::KucRootBindingReceipt;
fn observe(receipt: &KucRootBindingReceipt) -> bool { receipt.consumed_once() }
"#;
    let (_, violations) = scan_host_source(source)?;
    assert!(
        violations.is_empty(),
        "receipt observation rejected: {violations:?}"
    );
    Ok(())
}

#[test]
fn strict_driver_accepts_only_canonical_pointer_helpers() -> io::Result<()> {
    let source = r#"
#![cfg(test)]
use crate::search_navigation::rendered_root_tests::support::render::{
    pointer_move, pointer_press, pointer_release,
};
fn drive() { let _ = (pointer_move, pointer_press, pointer_release); }
"#;
    let (_, violations) = scan_host_source(source)?;
    assert!(
        violations.is_empty(),
        "canonical helpers rejected: {violations:?}"
    );
    Ok(())
}

#[test]
fn strict_driver_rejects_unknown_or_other_module_render_helpers() -> io::Result<()> {
    for source in [
        "#![cfg(test)]\nuse crate::search_navigation::rendered_root_tests::support::render::fake_renderer;",
        "#![cfg(test)]\nuse crate::other::render::pointer_move;",
        "#![cfg(test)]\nuse crate::search_navigation::rendered_root_tests::support::other::rasterize;",
    ] {
        let (_, violations) = scan_host_source(source)?;
        assert!(
            violations
                .iter()
                .any(|finding| finding.rule == "storybook-host-ui-duplication"),
            "noncanonical helper accepted: {source}"
        );
    }
    Ok(())
}
#[path = "storybook_host_guard_test_policy_selection_tests.rs"]
mod selection_tests;
