use super::{TestResult, fixture::Fixture};
use crate::{DocumentSelectionOutcome, FunctionalEditorHost, WorkspaceViewMode};

#[test]
fn dirty_registered_target_is_reused_and_keeps_host_state() -> TestResult {
    let mut fixture = Fixture::new(Some(0), true)?;
    fixture.owner.coordinator.set_search_modal_open(true);
    let result = fixture
        .owner
        .select_markdown_hit(&ignored_range_hit(&fixture.paths[0], 17))?;
    result.binding_epoch?;
    assert!(matches!(
        result.outcome.outcome,
        DocumentSelectionOutcome::ReusedText
    ));
    assert_eq!(
        fixture.owner.coordinator.active_path(),
        Some(fixture.paths[0].as_path())
    );
    assert_eq!(fixture.owner.coordinator.scroll_to_line(), Some(17));
    assert!(!fixture.owner.coordinator.search_modal_open());
    assert_eq!(
        fixture.owner.coordinator.active_view_mode(),
        WorkspaceViewMode::CodeOnly
    );
    fixture.unchanged_hosts()
}

#[test]
fn existing_target_jump_applies_mode_rule_for_every_mode() -> TestResult {
    for (initial, expected) in [
        (WorkspaceViewMode::PreviewOnly, WorkspaceViewMode::CodeOnly),
        (WorkspaceViewMode::CodeOnly, WorkspaceViewMode::CodeOnly),
        (WorkspaceViewMode::Split, WorkspaceViewMode::Split),
    ] {
        let mut fixture = Fixture::new(Some(0), false)?;
        fixture.owner.coordinator.set_active_view_mode(initial);
        let result = fixture
            .owner
            .select_document_and_jump(&fixture.paths[0], 9)?;
        result.binding_epoch?;
        assert!(matches!(
            result.outcome.outcome,
            DocumentSelectionOutcome::ReusedText
        ));
        assert_eq!(fixture.owner.coordinator.active_view_mode(), expected);
        assert_eq!(fixture.owner.coordinator.scroll_to_line(), Some(9));
    }
    Ok(())
}

#[test]
fn new_target_opens_and_persists_workspace_without_changing_file() -> TestResult {
    let mut fixture = Fixture::new(Some(0), false)?;
    let target = fixture.directory.path().join("new.md");
    std::fs::write(&target, "before\n")?;
    let result = fixture
        .owner
        .select_markdown_hit(&ignored_range_hit(&target, 4))?;
    result.binding_epoch?;
    assert!(matches!(
        result.outcome.outcome,
        DocumentSelectionOutcome::OpenedText
    ));
    assert!(matches!(result.outcome.append_save, Some(Ok(_))));
    assert_workspace_saved(&fixture, &target)?;
    assert_eq!(std::fs::read_to_string(target)?, "before\n");
    assert_eq!(fixture.owner.coordinator.scroll_to_line(), Some(4));
    Ok(())
}

fn assert_workspace_saved(fixture: &Fixture, path: &std::path::Path) -> TestResult {
    let saved = fixture.saved()?;
    let tabs = saved["workspace"]["open_tabs"]
        .as_array()
        .ok_or("saved tabs")?;
    assert!(
        tabs.iter()
            .any(|entry| entry == path.to_string_lossy().as_ref())
    );
    Ok(())
}

fn ignored_range_hit(path: &std::path::Path, line_index: usize) -> crate::WorkspaceContentHit {
    crate::WorkspaceContentHit {
        path: path.to_path_buf(),
        line_index,
        byte_range: usize::MAX..usize::MAX,
        snippet: "display snippet".into(),
    }
}

#[test]
fn new_read_only_target_opens_and_rejects_save() -> TestResult {
    let mut fixture = Fixture::new(Some(0), false)?;
    fixture.owner.context.policy.read_only = true;
    let target = fixture.directory.path().join("readonly.md");
    std::fs::write(&target, "unchanged\n")?;
    let result = fixture.owner.select_document_and_jump(&target, 6)?;
    result.binding_epoch?;
    assert!(matches!(
        result.outcome.outcome,
        DocumentSelectionOutcome::OpenedText
    ));
    let host = fixture
        .owner
        .coordinator
        .active_host()
        .ok_or("missing active host")?;
    assert!(host.state().read_only);
    assert_read_only_save_rejection(host);
    assert_eq!(std::fs::read_to_string(target)?, "unchanged\n");
    assert_eq!(fixture.owner.coordinator.scroll_to_line(), Some(6));
    Ok(())
}

#[test]
fn unloaded_registered_missing_target_preserves_report_and_runs_jump_effects() -> TestResult {
    let mut fixture = Fixture::new(Some(0), true)?;
    fixture.owner.coordinator.set_search_modal_open(true);
    let result = fixture
        .owner
        .select_document_and_jump(&fixture.paths[1], 23)?;
    result.binding_epoch?;
    assert!(matches!(
        result.outcome.outcome,
        DocumentSelectionOutcome::RetainedUnloaded(_)
    ));
    assert_eq!(
        fixture.owner.coordinator.active_path(),
        Some(fixture.paths[1].as_path())
    );
    assert_eq!(fixture.owner.coordinator.scroll_to_line(), Some(23));
    assert!(!fixture.owner.coordinator.search_modal_open());
    assert_eq!(
        fixture.owner.coordinator.active_view_mode(),
        WorkspaceViewMode::CodeOnly
    );
    fixture.expected.raw = Some(1);
    fixture.unchanged_hosts()
}

fn assert_read_only_save_rejection(host: &FunctionalEditorHost) {
    assert!(matches!(
        host.shared().borrow_mut().prepare_save(),
        Err(crate::HostError::Editing(
            katana_language_editor::editing::EditingError::ReadOnly
        ))
    ));
}

#[test]
fn unregistered_invalid_utf8_keeps_load_failure_and_runs_jump_effects() -> TestResult {
    let mut fixture = Fixture::new(Some(0), true)?;
    let invalid = fixture.directory.path().join("invalid.md");
    std::fs::write(&invalid, [0xff, 0xfe])?;
    fixture.owner.coordinator.set_search_modal_open(true);
    let result = fixture.owner.select_document_and_jump(&invalid, 31)?;
    result.binding_epoch?;
    assert!(matches!(
        result.outcome.outcome,
        DocumentSelectionOutcome::ForegroundLoadFailed(_)
    ));
    assert_eq!(
        fixture.owner.coordinator.active_path(),
        Some(fixture.paths[0].as_path())
    );
    assert_eq!(fixture.owner.coordinator.scroll_to_line(), Some(31));
    assert!(!fixture.owner.coordinator.search_modal_open());
    assert_eq!(
        fixture.owner.coordinator.active_view_mode(),
        WorkspaceViewMode::CodeOnly
    );
    fixture.unchanged_hosts()
}
