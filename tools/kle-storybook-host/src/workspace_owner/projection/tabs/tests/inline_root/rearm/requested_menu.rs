#![cfg(test)]

use super::{Scenario, TestResult, has_button, open_tab_menu};
use std::path::{Path, PathBuf};

type Snapshot = (
    Vec<crate::WorkspaceDocumentView>,
    Vec<crate::TextTabGroup>,
    crate::CallerOwnedDocuments,
    crate::ActiveDocumentView,
    Option<usize>,
    Result<u64, crate::WorkspaceOwnerFault>,
    Vec<(PathBuf, Vec<u8>)>,
);

#[test]
fn inline_start_replaces_existing_tab_menu_and_clears_request_once() -> TestResult {
    let mut scenario = Scenario::new()?;
    let before = capture(&scenario)?;
    open_tab_menu(&mut scenario)?;
    let requested = request_inline_rename(&scenario);
    // KUC の計測済み領域は初回から入力可能だが、開始通知は表示確定後。
    assert_pending_phase(&mut scenario, false, true)?;
    assert_pending_phase(&mut scenario, false, true)?;
    assert_committed(&mut scenario, requested)?;
    assert_eq!(capture(&scenario)?, before);
    assert!(scenario.log.drain().is_empty());
    Ok(())
}

fn capture(scenario: &Scenario) -> TestResult<Snapshot> {
    let owner = scenario.owner.borrow();
    let view = owner.view();
    let mut files = Vec::new();
    collect_files(scenario._directory.path(), &mut files)?;
    files.sort_by(|a, b| a.0.cmp(&b.0));
    Ok((
        view.documents,
        view.groups.groups().to_vec(),
        view.settings.clone(),
        view.active,
        view.raw_active_index,
        view.binding_epoch,
        files,
    ))
}

fn collect_files(root: &Path, files: &mut Vec<(PathBuf, Vec<u8>)>) -> TestResult {
    for entry in std::fs::read_dir(root)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_files(&path, files)?;
        } else {
            files.push((path.clone(), std::fs::read(path)?));
        }
    }
    Ok(())
}

fn request_inline_rename(scenario: &Scenario) -> uuid::Uuid {
    let before = scenario.owner.borrow().inline_rename_request_generation;
    scenario
        .owner
        .borrow_mut()
        .request_inline_rename_group("g".into());
    let requested = scenario.owner.borrow().inline_rename_request_generation;
    assert_ne!(requested, before);
    assert_eq!(
        scenario.owner.borrow().pending_inline_rename_group(),
        Some("g")
    );
    requested
}

fn assert_pending_phase(scenario: &mut Scenario, disabled: bool, focused: bool) -> TestResult {
    let output = scenario.refresh()?;
    assert_editor_phase(&output, disabled, focused)?;
    assert!(!has_button(&output, "Close Others")?);
    assert_eq!(
        scenario.owner.borrow().pending_inline_rename_group(),
        Some("g")
    );
    Ok(())
}

fn assert_committed(scenario: &mut Scenario, requested: uuid::Uuid) -> TestResult {
    let output = scenario.refresh()?;
    assert_editor_phase(&output, false, true)?;
    assert!(!has_button(&output, "Close Others")?);
    assert_eq!(scenario.owner.borrow().pending_inline_rename_group(), None);
    let cleared = scenario.owner.borrow().inline_rename_request_generation;
    assert_ne!(cleared, requested);
    for _ in 0..2 {
        let output = scenario.refresh()?;
        assert_editor_phase(&output, false, true)?;
        assert!(!has_button(&output, "Close Others")?);
        let owner = scenario.owner.borrow();
        assert_eq!(owner.inline_rename_request_generation, cleared);
        assert_eq!(owner.pending_inline_rename_group(), None);
    }
    assert!(
        !scenario
            .owner
            .borrow_mut()
            .clear_pending_inline_rename_group("g")
    );
    assert_eq!(
        scenario.owner.borrow().inline_rename_request_generation,
        cleared
    );
    Ok(())
}

fn assert_editor_phase(output: &egui::FullOutput, disabled: bool, focused: bool) -> TestResult {
    let tree = output
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("missing AX tree")?;
    let editors = tree
        .nodes
        .iter()
        .filter(|(_, node)| is_editor(node))
        .collect::<Vec<_>>();
    assert!(matches!(editors.as_slice(), [(id, node)]
        if node.value() == Some("Group") && node.is_disabled() == disabled
            && (*id == tree.focus) == focused));
    Ok(())
}

fn is_editor(node: &egui::accesskit::Node) -> bool {
    node.role() == egui::accesskit::Role::TextInput && node.label() == Some("Group name")
}
