use super::scan_host_source;
use std::io;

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
