use super::{Fixture, StorybookHost, TestResult, active, input, open};
use crate::functional_run::FunctionalRunState;
use egui::accesskit::{Action, ActionRequest, NodeId, Role, TreeId, TreeUpdate};
use std::collections::BTreeSet;

const FILENAME: &str = "Filename";
const MARKDOWN: &str = "Markdown content";

#[derive(Clone, Copy, Debug)]
enum Route {
    Pointer,
    Keyboard,
    AccessKit,
}

#[test]
fn workspace_search_switches_modes_with_pointer_keyboard_and_accesskit() -> TestResult {
    for route in [Route::Pointer, Route::AccessKit, Route::Keyboard] {
        let fixture = Fixture::new()?;
        let mut host = fixture.start(Vec::new())?;
        let before = active(&host)?;
        open(&host)?;
        observe(&mut host, Vec::new())?;
        let tree = observe(&mut host, Vec::new())?;
        let markdown = activate(&mut host, &tree, route, MARKDOWN)?;
        check_query_focus(&markdown, MARKDOWN)?;
        assert_eq!(active(&host)?, before);
        let filename = activate(&mut host, &markdown, route, FILENAME)?;
        check_query_focus(&filename, FILENAME)?;
        assert_eq!(active(&host)?, before);
    }
    Ok(())
}

fn activate(
    host: &mut StorybookHost,
    tree: &TreeUpdate,
    route: Route,
    label: &str,
) -> TestResult<TreeUpdate> {
    let (id, node) = mode_button(tree, label)?;
    match route {
        Route::Pointer => click_mode(host, node),
        Route::AccessKit => observe(
            host,
            vec![egui::Event::AccessKitActionRequest(ActionRequest {
                action: Action::Click,
                target_tree: TreeId::ROOT,
                target_node: id,
                data: None,
            })],
        ),
        Route::Keyboard => {
            focus_mode(host, tree.focus, id)?;
            observe(host, input::key(egui::Key::Enter))
        }
    }
}

fn click_mode(host: &mut StorybookHost, node: &egui::accesskit::Node) -> TestResult<TreeUpdate> {
    let b = node.bounds().ok_or("missing mode button bounds")?;
    let pos = egui::pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32);
    observe(
        host,
        vec![egui::Event::PointerMoved(pos), pointer(pos, true)],
    )?;
    observe(host, vec![pointer(pos, false)])
}

fn mode_button<'a>(
    tree: &'a TreeUpdate,
    label: &str,
) -> TestResult<(NodeId, &'a egui::accesskit::Node)> {
    assert_eq!(tree.tree_id, TreeId::ROOT);
    let mut nodes = tree.nodes.iter().filter(|(_, node)| {
        node.role() == Role::Button
            && node.label() == Some(label)
            && !node.is_disabled()
            && !node.is_hidden()
    });
    let (id, node) = nodes.next().ok_or("missing workspace search mode button")?;
    assert!(nodes.next().is_none());
    Ok((*id, node))
}

fn focus_mode(host: &mut StorybookHost, mut current: NodeId, target: NodeId) -> TestResult {
    let mut seen = BTreeSet::new();
    while current != target && seen.insert(current) {
        current = observe(host, FunctionalRunState::tab())?.focus;
    }
    if current != target {
        return Err(format!("Markdown button was not reached by Tab; observed {seen:?}").into());
    }
    Ok(())
}

fn check_query_focus(tree: &TreeUpdate, label: &str) -> TestResult {
    let node = tree
        .nodes
        .iter()
        .find_map(|(id, node)| (*id == tree.focus).then_some(node))
        .ok_or("focused node not present")?;
    assert_eq!(node.role(), Role::TextInput);
    assert_eq!(node.label(), Some(label));
    Ok(())
}

fn observe(host: &mut StorybookHost, events: Vec<egui::Event>) -> TestResult<TreeUpdate> {
    let mut raw = FunctionalRunState::input();
    raw.events = events;
    Ok(host
        .input_observed_frame(raw, |_| Ok(()))?
        .accesskit
        .ok_or("missing AX")?)
}

fn pointer(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}
