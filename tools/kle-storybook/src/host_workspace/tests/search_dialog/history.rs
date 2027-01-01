use super::{Fixture, StorybookHost, TestResult, active, input, open};
use crate::functional_run::FunctionalRunState;
use crate::host_types_runtime::host_workspace::diagnostics::DiagnosticRecord;
use egui::accesskit::{Action, ActionRequest, NodeId, Role, TreeId, TreeUpdate};
use kle_storybook_host::WorkspaceDialogOutcome;

const FIRST: &str = "first marker";
const SECOND: &str = "second marker";
const CLEAR: &str = "Clear history";
const DELETE: &str = "Delete history";
const MARKDOWN: &str = "Markdown content";
const TARGET: &str = "history target.md";

#[test]
fn markdown_history_select_delete_and_clear_reach_the_workspace_once() -> TestResult {
    let fixture = Fixture::new()?;
    let path = fixture.directory.path().join(TARGET);
    let body = format!("{FIRST}\n{SECOND}\n");
    std::fs::write(&path, &body)?;
    let mut host = fixture.start(Vec::new())?;
    let before = active(&host)?;
    open(&host)?;
    frame(&mut host, Vec::new())?;
    let initial = frame(&mut host, Vec::new())?;
    send_action(&mut host, Action::Click, button(&initial, MARKDOWN)?)?;

    search_and_clear(&mut host, FIRST)?;
    let history = search_and_clear(&mut host, SECOND)?;
    assert!(button(&history, FIRST).is_ok());
    assert!(button(&history, SECOND).is_ok());

    let selected = click_once(&mut host, button(&history, FIRST)?)?;
    assert_query(&selected, FIRST)?;
    button(&selected, TARGET)?;
    let history = clear_query(&mut host, &selected)?;
    delete_and_clear(&mut host, &history)?;
    assert_eq!(active(&host)?, before);
    assert_eq!(std::fs::read_to_string(path)?, body);
    Ok(())
}

fn delete_and_clear(host: &mut StorybookHost, history: &TreeUpdate) -> TestResult {
    let deletes = buttons(history, DELETE);
    let [delete, _] = deletes.as_slice() else {
        return Err("expected two delete history buttons".into());
    };
    let after_delete = click_once(host, *delete)?;
    assert_eq!(buttons(&after_delete, DELETE).len(), 1);
    assert_eq!(
        usize::from(button(&after_delete, FIRST).is_ok())
            + usize::from(button(&after_delete, SECOND).is_ok()),
        1
    );

    let empty = click_once(host, button(&after_delete, CLEAR)?)?;
    assert!(buttons(&empty, DELETE).is_empty());
    assert!(buttons(&empty, CLEAR).is_empty());
    assert_query(&empty, "")
}

fn search_and_clear(host: &mut StorybookHost, query: &str) -> TestResult<TreeUpdate> {
    frame(host, vec![egui::Event::Text(query.to_owned())])?;
    let tree = frame(host, Vec::new())?;
    assert_query(&tree, query)?;
    clear_query(host, &tree)
}

fn clear_query(host: &mut StorybookHost, tree: &TreeUpdate) -> TestResult<TreeUpdate> {
    let (id, _) = query(tree)?;
    if tree.focus != id {
        send_action(host, Action::Focus, id)?;
    }
    frame(host, FunctionalRunState::select_all())?;
    frame(host, input::key(egui::Key::Backspace))?;
    let empty = frame(host, Vec::new())?;
    assert_query(&empty, "")?;
    Ok(empty)
}

fn query(tree: &TreeUpdate) -> TestResult<(NodeId, &egui::accesskit::Node)> {
    let mut matches = tree
        .nodes
        .iter()
        .filter(|(_, node)| node.role() == Role::TextInput && node.label() == Some(MARKDOWN));
    let (id, node) = matches.next().ok_or("missing Markdown query")?;
    assert!(matches.next().is_none());
    Ok((*id, node))
}

fn assert_query(tree: &TreeUpdate, expected: &str) -> TestResult {
    assert_eq!(query(tree)?.1.value().unwrap_or_default(), expected);
    Ok(())
}

fn buttons(tree: &TreeUpdate, label: &str) -> Vec<NodeId> {
    tree.nodes
        .iter()
        .filter(|(_, node)| {
            node.role() == Role::Button
                && node.label() == Some(label)
                && node.supports_action(Action::Click)
                && !node.is_disabled()
                && !node.is_hidden()
        })
        .map(|(id, _)| *id)
        .collect()
}

fn button(tree: &TreeUpdate, label: &str) -> TestResult<NodeId> {
    let ids = buttons(tree, label);
    let [id] = ids.as_slice() else {
        return Err(format!(
            "expected one enabled {label} button, observed {}",
            ids.len()
        )
        .into());
    };
    Ok(*id)
}

fn click_once(host: &mut StorybookHost, id: NodeId) -> TestResult<TreeUpdate> {
    let before = updates(host);
    send_action(host, Action::Click, id)?;
    assert_eq!(updates(host), before + 1);
    let settled = frame(host, Vec::new())?;
    assert_eq!(updates(host), before + 1);
    Ok(settled)
}

fn send_action(host: &mut StorybookHost, action: Action, id: NodeId) -> TestResult<TreeUpdate> {
    frame(
        host,
        vec![egui::Event::AccessKitActionRequest(ActionRequest {
            action,
            target_tree: TreeId::ROOT,
            target_node: id,
            data: None,
        })],
    )
}

fn frame(host: &mut StorybookHost, events: Vec<egui::Event>) -> TestResult<TreeUpdate> {
    let mut raw = FunctionalRunState::input();
    raw.events = events;
    Ok(host
        .input_observed_frame(raw, |_| Ok(()))?
        .accesskit
        .ok_or("missing workspace search AccessKit tree")?)
}

fn updates(host: &StorybookHost) -> usize {
    host.diagnostics
        .delivered()
        .into_iter()
        .filter(|sample| {
            matches!(
                &sample.record,
                DiagnosticRecord::DialogEffect {
                    outcome: WorkspaceDialogOutcome::Updated,
                    ..
                }
            )
        })
        .count()
}
