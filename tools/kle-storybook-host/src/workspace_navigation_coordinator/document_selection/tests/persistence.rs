use super::super::{DocumentSelectionOutcome, SelectionIntent};
use super::{
    expected,
    foreground::assert_expanded,
    support::{TestResult, saved, with_fixture},
};
use crate::{SaveOutcome, SaveStage, WorkspaceSaveReport};
use std::fs;

pub(super) fn success(report: &WorkspaceSaveReport) {
    assert_eq!(
        report.attempts.iter().map(|a| a.stage).collect::<Vec<_>>(),
        vec![
            SaveStage::SettingsSerialize,
            SaveStage::SettingsPrepareDir,
            SaveStage::SettingsWrite,
            SaveStage::WorkspaceDecision,
            SaveStage::GlobalDecision,
            SaveStage::GlobalPrepareDir,
            SaveStage::GlobalSerialize,
            SaveStage::GlobalWrite,
            SaveStage::V2Serialize,
            SaveStage::V2PrepareDir,
            SaveStage::V2Write,
        ]
    );
    for attempt in &report.attempts {
        assert!(matches!(attempt.outcome, SaveOutcome::Succeeded));
    }
}

#[test]
fn new_foreground_append_saves_full_json_after_ancestor_update_and_existing_skips() -> TestResult {
    with_fixture(|f| {
        let old = f.seed_active()?;
        let path = f.write("deep/child/new.md", b"fresh disk")?;
        let report = f.select(&path, SelectionIntent::Foreground, true);
        assert!(matches!(
            report.outcome,
            DocumentSelectionOutcome::OpenedText
        ));
        success(&saved(report)?);
        assert!(f.nav.active_host().ok_or("new host")?.state().read_only);
        super::preservation::reject_readonly(f.nav.active_host().ok_or("new readonly host")?)?;
        assert_eq!(f.nav.active_path(), Some(path.as_path()));
        assert_eq!(f.nav.scroll_to_line(), None);
        assert!(f.nav.search_modal_open());
        assert_expanded(f, &path);
        let tabs = [(old, false), (path.clone(), false)];
        expected::all(f, &tabs, Some(1), &expected::ancestors(&path))?;
        let before = fs::read(f.session_path()?)?;
        let report = f.select(&path, SelectionIntent::Foreground, false);
        assert!(matches!(
            report.outcome,
            DocumentSelectionOutcome::ReusedText
        ));
        assert!(report.append_save.is_none());
        assert_eq!(fs::read(f.session_path()?)?, before);
        assert_eq!(fs::read(path)?, b"fresh disk");
        Ok(())
    })
}

#[test]
fn new_background_each_append_has_complete_intermediate_json_and_duplicate_has_none() -> TestResult
{
    with_fixture(|f| {
        let a = f.path("A.md");
        let b = f.path("B.md");
        success(&saved(f.select(&a, SelectionIntent::Background, false))?);
        expected::all(f, &[(a.clone(), false)], None, &["x".into()])?;
        let first = fs::read(f.session_path()?)?;
        let report = f.select(&a, SelectionIntent::Background, true);
        assert!(matches!(
            report.outcome,
            DocumentSelectionOutcome::BackgroundExisting
        ));
        assert!(report.append_save.is_none());
        assert_eq!(fs::read(f.session_path()?)?, first);
        success(&saved(f.select(&b, SelectionIntent::Background, false))?);
        expected::all(f, &[(a, false), (b, false)], None, &["x".into()])
    })
}

#[test]
fn failed_foreground_expansion_is_saved_by_later_background_append_same_workspace() -> TestResult {
    with_fixture(|f| {
        let active = f.seed_active()?;
        let bad = f.path("failed/deep/missing.md");
        let before = fs::read(f.path("settings/settings.json"))?;
        let report = f.select(&bad, SelectionIntent::Foreground, false);
        assert!(matches!(
            report.outcome,
            DocumentSelectionOutcome::ForegroundLoadFailed(_error)
        ));
        assert!(report.append_save.is_none());
        assert_eq!(fs::read(f.path("settings/settings.json"))?, before);
        let later = f.path("later.md");
        success(&saved(f.select(
            &later,
            SelectionIntent::Background,
            false,
        ))?);
        expected::all(
            f,
            &[(active, false), (later, false)],
            Some(0),
            &expected::ancestors(&bad),
        )?;
        assert_eq!(f.nav.scroll_to_line(), Some(37));
        Ok(())
    })
}
