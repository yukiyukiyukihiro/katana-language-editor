use super::{TestResult, fixture::Fixture, snapshot::OwnerSnapshot};
use crate::{
    AppGroupStore, DocumentSelectionOutcome, InlineRenameDelivery, SaveFailure, SaveOutcome,
    SaveStage,
};
use std::fs;

fn create(f: &mut Fixture, member: usize) -> TestResult<String> {
    let operation = f.owner.create_group_and_open(
        "New group".into(),
        "#123456".into(),
        vec![f.paths[member].clone()],
    )?;
    operation.binding_epoch?;
    Ok(operation.outcome.group_id)
}

#[test]
fn starts_empty_and_retains_created_report_id() -> TestResult {
    let mut f = Fixture::new(None, false)?;
    assert_eq!(f.owner.pending_inline_rename_group(), None);
    let id = create(&mut f, 0)?;
    assert_eq!(f.owner.pending_inline_rename_group(), Some(id.as_str()));
    Ok(())
}

#[test]
fn clear_requires_matching_id_and_changes_only_the_request() -> TestResult {
    let mut f = Fixture::new(None, false)?;
    let id = create(&mut f, 0)?;
    let before = OwnerSnapshot::capture(&f)?;
    assert!(!f.owner.clear_pending_inline_rename_group("other-group"));
    assert_eq!(f.owner.pending_inline_rename_group(), Some(id.as_str()));
    before.unchanged(&f)?;
    let view = f.owner.view();
    let groups = view.groups.groups().to_vec();
    let documents = view.documents.clone();
    let epoch = view.binding_epoch;
    let disk = f.disk()?;
    let revision = f.owner.projection.revision;
    assert!(f.owner.clear_pending_inline_rename_group(&id));
    assert_eq!(f.owner.pending_inline_rename_group(), None);
    assert!(!f.owner.clear_pending_inline_rename_group(&id));
    let after = f.owner.view();
    assert_eq!(after.groups.groups(), groups);
    assert_eq!(after.documents, documents);
    assert_eq!(after.binding_epoch, epoch);
    assert_eq!(f.owner.projection.revision, revision);
    assert_eq!(f.disk()?, disk);
    f.unchanged_hosts()
}

#[test]
fn next_creation_replaces_the_single_pending_request() -> TestResult {
    let mut f = Fixture::new(None, false)?;
    // 原本は時刻IDの衝突を許すため、時計の一意性ではなく既存要求の置換を検査する。
    f.owner.pending_inline_rename_group = Some("g".into());
    let created = create(&mut f, 2)?;
    assert_eq!(
        f.owner.pending_inline_rename_group(),
        Some(created.as_str())
    );
    Ok(())
}

#[test]
fn save_failure_keeps_created_group_request() -> TestResult {
    let mut f = Fixture::new(None, false)?;
    let settings_directory = f.directory.path().join("settings-blocker");
    fs::create_dir(&settings_directory)?;
    f.owner.context.store =
        AppGroupStore::new(settings_directory, f.directory.path().join("global.json"));
    let operation = f.owner.create_group_and_open(
        "Failed save".into(),
        "#123456".into(),
        vec![f.paths[0].clone()],
    )?;
    operation.binding_epoch?;
    let id = operation.outcome.group_id;
    let save = operation.outcome.dispatch.save_before_open?;
    assert!(save.attempts.iter().any(|attempt| {
        attempt.stage == SaveStage::SettingsWrite
            && matches!(attempt.outcome, SaveOutcome::Failed(SaveFailure::Io { .. }))
    }));
    assert_eq!(f.owner.pending_inline_rename_group(), Some(id.as_str()));
    Ok(())
}

#[test]
fn open_failure_keeps_created_group_request() -> TestResult {
    let mut f = Fixture::new(None, false)?;
    let missing = f.directory.path().join("not-open-missing.md");
    let operation = f.owner.create_group_and_open(
        "Missing member".into(),
        "#123456".into(),
        vec![missing.clone()],
    )?;
    operation.binding_epoch?;
    assert_eq!(operation.outcome.dispatch.to_open, vec![missing]);
    let id = operation.outcome.group_id;
    assert_eq!(
        operation.outcome.inline_rename,
        InlineRenameDelivery::Undelivered {
            group_id: id.clone()
        }
    );
    let first = operation.outcome.dispatch.first.ok_or("open result")?;
    assert!(matches!(
        first.outcome,
        DocumentSelectionOutcome::ForegroundLoadFailed(_)
    ));
    assert_eq!(f.owner.pending_inline_rename_group(), Some(id.as_str()));
    Ok(())
}

#[test]
fn requests_are_independent_between_owners() -> TestResult {
    let mut first = Fixture::new(None, false)?;
    let mut second = Fixture::new(None, false)?;
    let first_id = create(&mut first, 0)?;
    let second_id = create(&mut second, 0)?;
    assert_eq!(
        first.owner.pending_inline_rename_group(),
        Some(first_id.as_str())
    );
    assert_eq!(
        second.owner.pending_inline_rename_group(),
        Some(second_id.as_str())
    );
    first.owner.clear_pending_inline_rename_group(&first_id);
    assert_eq!(first.owner.pending_inline_rename_group(), None);
    assert_eq!(
        second.owner.pending_inline_rename_group(),
        Some(second_id.as_str())
    );
    Ok(())
}
