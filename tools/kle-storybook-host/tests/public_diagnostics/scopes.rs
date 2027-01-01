use super::{RetainedDiagnostics, TestResult, accesskit_click, lint_document_rule};
use egui::accesskit::{self, NodeId};
use katana_ui_core::molecule::{DiagnosticsList, DiagnosticsListEvent};
use std::fs;

const ALL: &str = "開いているタブ";
const ACTIVE: &str = "現在のタブ";

#[test]
fn public_root_switches_between_real_open_and_active_document_diagnostics() -> TestResult {
    let directory = tempfile::tempdir()?;
    let active_file = directory.path().join("active.md");
    let other_file = directory.path().join("other.md");
    fs::write(&active_file, "# Active\n\nMissing final newline")?;
    fs::write(&other_file, "# Other\n\nTrailing spaces   \n")?;
    let active = lint_document_rule(&active_file, "MD047")?;
    let other = lint_document_rule(&other_file, "MD009")?;
    let active_label = format!("Warning: {}", active.message);
    let other_label = format!("Warning: {}", other.message);

    let list = DiagnosticsList::new("Problems")
        .scope("open", ALL, ALL)
        .scope("active", ACTIVE, ACTIVE)
        .item(active.scopes(["open", "active"]))
        .item(other.scope("open"));
    let mut root = RetainedDiagnostics::with_list(list)?;
    let initial = root
        .frame(Vec::new())?
        .ok_or("missing initial AccessKit tree")?;
    assert!(contains_label(&initial, &active_label));
    assert!(contains_label(&initial, &other_label));

    let active_scope = click_target(&initial, ACTIVE)?;
    root.frame(vec![accesskit_click(active_scope)])?;
    let active_tree = root
        .frame(Vec::new())?
        .ok_or("missing active AccessKit tree")?;
    assert!(contains_label(&active_tree, &active_label));
    assert!(!contains_label(&active_tree, &other_label));

    let open_scope = click_target(&active_tree, ALL)?;
    root.frame(vec![accesskit_click(open_scope)])?;
    let open_tree = root
        .frame(Vec::new())?
        .ok_or("missing open AccessKit tree")?;
    assert!(contains_label(&open_tree, &active_label));
    assert!(contains_label(&open_tree, &other_label));
    assert!(matches!(
        root.dispatch.diagnostics.as_slice(),
        [
            DiagnosticsListEvent::ScopeSelected { scope_key: active },
            DiagnosticsListEvent::ScopeSelected { scope_key: open },
        ] if active.as_str() == "active" && open.as_str() == "open"
    ));
    Ok(())
}

fn contains_label(tree: &accesskit::TreeUpdate, label: &str) -> bool {
    tree.nodes
        .iter()
        .any(|(_, node)| !node.is_hidden() && node.label() == Some(label))
}

fn click_target(tree: &accesskit::TreeUpdate, label: &str) -> TestResult<NodeId> {
    let mut matches = tree.nodes.iter().filter_map(|(id, node)| {
        (!node.is_hidden()
            && node.supports_action(accesskit::Action::Click)
            && node.label() == Some(label))
        .then_some(*id)
    });
    let id = matches
        .next()
        .ok_or_else(|| format!("missing {label} scope"))?;
    assert!(matches.next().is_none());
    Ok(id)
}
