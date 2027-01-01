use super::{Fixture, StorybookHost, TestResult, active, open};
use crate::functional_run::FunctionalRunState;
use egui::accesskit::{Action, ActionRequest, NodeId, Role, TreeId, TreeUpdate};

const FILES: [&str; 4] = ["apples.md", "apples.rs", "draft apples.md", "citrus.md"];

#[test]
fn filename_filters_keep_valid_terms_when_the_search_regex_is_invalid() -> TestResult {
    let fixture = Fixture::new()?;
    for name in FILES {
        std::fs::write(fixture.directory.path().join(name), "fixture")?;
    }
    let mut host = fixture.start(Vec::new())?;
    let document = active(&host)?;
    open(&host)?;
    frame(&mut host, Vec::new())?;
    let start = frame(&mut host, Vec::new())?;

    let included = type_into(&mut host, &start, "Include", r"\.md$, [")?;
    let excluded = type_into(&mut host, &included, "Exclude", "^draft")?;
    let literal = type_into(&mut host, &excluded, "Filename", "apples")?;
    assert_eq!(visible_files(&literal), ["apples.md"]);

    let toggle = node(&literal, "Use regular expression", Role::Button)?;
    action(&mut host, Action::Click, toggle)?;
    let regex = frame(&mut host, Vec::new())?;
    let invalid = type_into(&mut host, &regex, "Filename", "[")?;
    assert_eq!(visible_files(&invalid), ["apples.md", "citrus.md"]);
    assert_eq!(active(&host)?, document);
    Ok(())
}

fn type_into(
    host: &mut StorybookHost,
    tree: &TreeUpdate,
    label: &str,
    value: &str,
) -> TestResult<TreeUpdate> {
    let id = node(tree, label, Role::TextInput)?;
    if tree.focus != id {
        assert_eq!(action(host, Action::Focus, id)?.focus, id);
    }
    frame(host, FunctionalRunState::select_all())?;
    frame(host, vec![egui::Event::Text(value.to_owned())])?;
    let settled = frame(host, Vec::new())?;
    assert!(
        settled
            .nodes
            .iter()
            .any(|(key, field)| { *key == id && field.value() == Some(value) })
    );
    Ok(settled)
}

fn node(tree: &TreeUpdate, label: &str, role: Role) -> TestResult<NodeId> {
    let mut found = tree.nodes.iter().filter(|(_, node)| {
        node.role() == role
            && node.label() == Some(label)
            && !node.is_hidden()
            && !node.is_disabled()
    });
    let (id, _) = found
        .next()
        .ok_or_else(|| format!("missing enabled {role:?} for {label}"))?;
    assert!(found.next().is_none());
    Ok(*id)
}

fn visible_files(tree: &TreeUpdate) -> Vec<&str> {
    let mut labels: Vec<_> = tree
        .nodes
        .iter()
        .filter_map(|(_, node)| {
            (node.role() == Role::Button && !node.is_hidden() && !node.is_disabled())
                .then(|| node.label())
                .flatten()
                .filter(|label| FILES.contains(label))
        })
        .collect();
    labels.sort_unstable();
    labels
}

fn action(host: &mut StorybookHost, action: Action, target_node: NodeId) -> TestResult<TreeUpdate> {
    frame(
        host,
        vec![egui::Event::AccessKitActionRequest(ActionRequest {
            action,
            target_tree: TreeId::ROOT,
            target_node,
            data: None,
        })],
    )
}

fn frame(host: &mut StorybookHost, events: Vec<egui::Event>) -> TestResult<TreeUpdate> {
    let mut raw = FunctionalRunState::input();
    raw.events = events;
    host.input_observed_frame(raw, |_| Ok(()))?
        .accesskit
        .ok_or_else(|| "missing workspace search AccessKit tree".into())
}
