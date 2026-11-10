use super::super::{TestResult, fixture::Fixture, snapshot::OwnerSnapshot};
use super::{recolor, rename};
use crate::{GroupLifecycleAction as Action, GroupPopupActionSelection as Selection};
use crate::{TextTabGroup, TextTabGroups};

type DocumentBytes = Vec<(std::path::PathBuf, Vec<u8>)>;

#[test]
fn empty_selection_leaves_owner_snapshot_unchanged() -> TestResult {
    let mut f = Fixture::new(None, false)?;
    let before = OwnerSnapshot::capture(&f)?;
    assert!(
        f.owner
            .apply_selected_group_popup_action(Selection::default())?
            .is_none()
    );
    before.unchanged(&f)
}

#[test]
fn selected_ungroup_applies_only_winner_and_preserves_failed_save_report() -> TestResult {
    let mut f = Fixture::new(None, false)?;
    add_other_group(&mut f);
    block_settings_file(&f)?;
    let report = apply_losing_actions_then_ungroup(&mut f)?;
    assert_save_failed(&report);
    assert_losing_actions_not_applied(&f)?;
    f.unchanged_hosts()
}

#[test]
fn successful_ungroup_persists_only_winner_without_changing_document_bytes() -> TestResult {
    let mut f = Fixture::new(None, false)?;
    add_other_group(&mut f);
    let before = document_bytes(&f)?;
    let report = apply_losing_actions_then_ungroup(&mut f)?;
    assert!(report.attempts.iter().any(|attempt| {
        attempt.stage == crate::SaveStage::V2Write
            && matches!(attempt.outcome, crate::SaveOutcome::Succeeded)
    }));
    assert_saved_groups(&f)?;
    assert_losing_actions_not_applied(&f)?;
    assert_eq!(document_bytes(&f)?, before);
    f.unchanged_hosts()
}

fn apply_losing_actions_then_ungroup(f: &mut Fixture) -> TestResult<crate::WorkspaceSaveReport> {
    let mut selection = Selection::default();
    selection.select(rename("g", "losing rename"))?;
    selection.select(recolor("g", "#abcdef"))?;
    selection.select(Action::Ungroup { id: "other".into() })?;
    let result = f.owner.apply_selected_group_popup_action(selection)?;
    let operation = result.ok_or("selected action missing")?;
    operation.binding_epoch?;
    Ok(operation.outcome?)
}

fn add_other_group(f: &mut Fixture) {
    let mut groups = f.owner.context.groups.groups().to_vec();
    groups.push(TextTabGroup {
        id: "other".into(),
        name: "Other".into(),
        color_hex: "#445566".into(),
        collapsed: false,
        members: vec![],
    });
    f.owner.context.groups = TextTabGroups::new(groups);
}

fn block_settings_file(f: &Fixture) -> TestResult {
    let settings = f.directory.path().join("settings.json");
    std::fs::rename(&settings, f.directory.path().join("settings.backup"))?;
    std::fs::create_dir(settings)?;
    Ok(())
}

fn assert_save_failed(report: &crate::WorkspaceSaveReport) {
    assert!(
        report
            .attempts
            .iter()
            .any(|attempt| attempt.stage == crate::SaveStage::SettingsWrite
                && matches!(
                    &attempt.outcome,
                    crate::SaveOutcome::Failed(crate::SaveFailure::Io { .. })
                ))
    );
}

fn assert_losing_actions_not_applied(f: &Fixture) -> TestResult {
    let group = f
        .owner
        .view()
        .groups
        .groups()
        .iter()
        .find(|group| group.id == "g")
        .ok_or("group g missing")?;
    assert_eq!(group.name, "Group");
    assert_eq!(group.color_hex, "#112233");
    assert!(
        !f.owner
            .view()
            .groups
            .groups()
            .iter()
            .any(|group| group.id == "other")
    );
    Ok(())
}

fn assert_saved_groups(f: &Fixture) -> TestResult {
    let root = f.directory.path();
    let path = f.owner.context.store.workspace_state_path(root)?;
    let saved: serde_json::Value = serde_json::from_slice(&std::fs::read(path)?)?;
    let groups = saved["groups"].as_array().ok_or("saved groups missing")?;
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0]["id"], "g");
    assert_eq!(groups[0]["name"], "Group");
    assert_eq!(groups[0]["color_hex"], "#112233");
    Ok(())
}

fn document_bytes(f: &Fixture) -> TestResult<DocumentBytes> {
    f.paths
        .iter()
        .filter(|path| path.is_file())
        .map(|path| Ok((path.clone(), std::fs::read(path)?)))
        .collect()
}
