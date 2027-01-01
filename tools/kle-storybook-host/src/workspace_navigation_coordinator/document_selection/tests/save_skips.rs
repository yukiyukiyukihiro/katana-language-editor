use super::super::SelectionIntent;
use super::{
    expected, literals,
    support::{Fixture, TestResult, read, saved, with_fixture},
};
use crate::text_document_registry::direct_selection::fixture::Records;
use crate::{SaveOutcome, SaveSkip, SaveStage};
use std::{fs, path::PathBuf};

#[test]
fn append_save_no_workspace_and_temporary_write_settings_only_complete_unknowns_preserved()
-> TestResult {
    for temporary in [false, true] {
        with_fixture(|f| {
            f.workspace.temporary = temporary;
            if !temporary {
                f.workspace.root = None;
            }
            settings_only(f, temporary)
        })?;
    }
    Ok(())
}

fn settings_only(f: &mut Fixture, temporary: bool) -> TestResult {
    let global_before = fs::read(f.path("global/workspace.json"))?;
    let path = f.path("unloaded.md");
    let report = saved(f.select(&path, SelectionIntent::Background, true))?;
    assert_eq!(report.attempts.len(), 4);
    let expected_skip = if temporary {
        SaveSkip::TemporaryWorkspace
    } else {
        SaveSkip::NoWorkspace
    };
    assert!(
        matches!(report.attempts[3].outcome, SaveOutcome::Skipped(reason) if reason == expected_skip)
    );
    assert_eq!(report.attempts[3].stage, SaveStage::WorkspaceDecision);
    assert_eq!(
        read(&f.path("settings/settings.json"))?,
        expected::settings(std::slice::from_ref(&path), None)
    );
    assert_eq!(f.documents.settings(), expected::settings(&[path], None));
    assert_eq!(fs::read(f.path("global/workspace.json"))?, global_before);
    assert_eq!(
        f.documents.global(),
        serde_json::from_str::<serde_json::Value>(literals::GLOBAL)?
    );
    assert!(!f.session_path()?.try_exists()?);
    assert_eq!(f.error, None);
    Ok(())
}

#[test]
fn unregistered_global_skips_only_global_and_still_writes_full_v2() -> TestResult {
    with_fixture(|f| {
        f.workspace.root = Some("unregistered".into());
        let before = fs::read(f.path("global/workspace.json"))?;
        let path = f.path("new.md");
        let report = saved(f.select(&path, SelectionIntent::Background, false))?;
        unregistered_stages(&report);
        assert_eq!(
            read(&f.path("settings/settings.json"))?,
            expected::settings(std::slice::from_ref(&path), None)
        );
        assert_eq!(fs::read(f.path("global/workspace.json"))?, before);
        let session = f
            .store
            .workspace_state_path(std::path::Path::new("unregistered"))?;
        let actual = read(&session)?;
        assert_eq!(
            actual,
            expected::session(&[(path, false)], None, &["x".into()])
        );
        Ok(())
    })
}

fn unregistered_stages(report: &crate::WorkspaceSaveReport) {
    assert!(
        report
            .attempts
            .iter()
            .any(|a| a.stage == SaveStage::GlobalDecision
                && matches!(
                    &a.outcome,
                    SaveOutcome::Skipped(SaveSkip::UnregisteredWorkspace)
                ))
    );
    assert!(
        report
            .attempts
            .iter()
            .any(|a| a.stage == SaveStage::V2Write && matches!(&a.outcome, SaveOutcome::Succeeded))
    );
}

#[test]
fn virtual_filter_preserves_raw_active_index_path_and_raw_group_members() -> TestResult {
    with_fixture(|f| {
        let active = f.seed_active()?;
        let virtual_path = PathBuf::from("Katana://active");
        f.nav.registry.append_unloaded(&virtual_path);
        Records::active(&mut f.nav.registry, Some(1));
        let next = f.path("next.md");
        saved(f.select(&next, SelectionIntent::Background, false))?;
        let tabs = [active.clone(), next.clone()];
        assert_eq!(f.documents.settings(), expected::settings(&tabs, Some(1)));
        assert_eq!(
            read(&f.path("settings/settings.json"))?,
            expected::settings(&tabs, Some(1))
        );
        expected::assert_session(
            f,
            expected::session(
                &[(active, false), (next, false)],
                Some(&virtual_path),
                &["x".into()],
            ),
        )?;
        assert_eq!(f.nav.active_path(), Some(virtual_path.as_path()));
        assert!(f.nav.active_host().is_none());
        assert_eq!(f.groups.groups(), super::support::groups());
        Ok(())
    })
}
