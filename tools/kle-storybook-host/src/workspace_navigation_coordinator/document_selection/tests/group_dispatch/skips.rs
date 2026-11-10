use super::{BFixture, TestResult, expected, literals, read, saved, with_fixture};
use crate::text_document_registry::direct_selection::fixture::Records;
use crate::{SaveOutcome, SaveSkip, SaveStage, WorkspaceSaveReport};
use std::{fs, path::PathBuf};

type ConfiguredFiles = (PathBuf, Vec<u8>, Vec<u8>);

#[test]
fn d23_no_root_temporary_unregistered_keep_existing_v2_and_global_bytes() -> TestResult {
    for skip in [
        SaveSkip::NoWorkspace,
        SaveSkip::TemporaryWorkspace,
        SaveSkip::UnregisteredWorkspace,
    ] {
        with_fixture(|f| run(f, skip))?;
    }
    Ok(())
}

fn run(f: &mut BFixture, skip: SaveSkip) -> TestResult {
    let (session, before, global) = configure(f, skip)?;
    let virtual_path = PathBuf::from("Katana://keep");
    f.nav.registry.append_unloaded(&virtual_path);
    Records::active(&mut f.nav.registry, Some(0));
    let tail = f.path("tail.md");
    let add = f.c_add("unknown", vec![virtual_path.clone(), tail.clone()], false);
    check_skip(&add.save_before_open?, skip);
    assert!(matches!(
        add.first.ok_or("first")?.outcome,
        super::DocumentSelectionOutcome::ForegroundLoadFailed(_error)
    ));
    f.nav.pending_document_loads.push_back(tail.clone());
    check_skip(&saved(f.c_poll(false).selection.ok_or("poll")?)?, skip);
    assert_eq!(fs::read(&session)?, before);
    assert_eq!(fs::read(f.path("global/workspace.json"))?, global);
    assert_eq!(
        f.documents.global(),
        serde_json::from_str::<serde_json::Value>(literals::GLOBAL)?
    );
    let settings = expected::settings(std::slice::from_ref(&tail), Some(0));
    assert_eq!(f.documents.settings(), settings);
    assert_eq!(read(&f.path("settings/settings.json"))?, settings);
    final_session(f, skip, tail, virtual_path)
}

fn configure(f: &mut BFixture, skip: SaveSkip) -> TestResult<ConfiguredFiles> {
    let session = f.session_path()?;
    fs::create_dir_all(session.parent().ok_or("session parent")?)?;
    fs::write(&session, b"{\"future\":[null,1,{}],\"version\":2}")?;
    let before = fs::read(&session)?;
    let global = fs::read(f.path("global/workspace.json"))?;
    match skip {
        SaveSkip::NoWorkspace => f.workspace.root = None,
        SaveSkip::TemporaryWorkspace => f.workspace.temporary = true,
        SaveSkip::UnregisteredWorkspace => f.workspace.root = Some("unregistered".into()),
        SaveSkip::PriorFailure => return Err("not a workspace branch".into()),
    }
    Ok((session, before, global))
}

fn check_skip(report: &WorkspaceSaveReport, skip: SaveSkip) {
    let stage = if skip == SaveSkip::UnregisteredWorkspace {
        SaveStage::GlobalDecision
    } else {
        SaveStage::WorkspaceDecision
    };
    assert!(
        report.attempts.iter().any(|a| a.stage == stage
            && matches!(a.outcome, SaveOutcome::Skipped(reason) if reason == skip))
    );
    for attempt in &report.attempts {
        assert!(!matches!(&attempt.outcome, SaveOutcome::Failed(_error)));
    }
}

fn final_session(f: &BFixture, skip: SaveSkip, tail: PathBuf, virtual_path: PathBuf) -> TestResult {
    assert_eq!(f.nav.active_path(), Some(virtual_path.as_path()));
    assert!(f.nav.active_host().is_none());
    if skip == SaveSkip::UnregisteredWorkspace {
        let path = f
            .store
            .workspace_state_path(std::path::Path::new("unregistered"))?;
        let mut actual = read(&path)?;
        actual["expanded_directories"]
            .as_array_mut()
            .ok_or("expanded")?
            .sort_by(|a, b| a.as_str().cmp(&b.as_str()));
        assert_eq!(actual, unregistered_session(&tail, &virtual_path));
    }
    assert_eq!(f.error, None);
    Ok(())
}

fn unregistered_session(tail: &std::path::Path, active: &std::path::Path) -> serde_json::Value {
    let mut session = expected::session(
        &[(tail.to_owned(), false)],
        Some(active),
        &expected::ancestors(tail),
    );
    /* WHY: unknown宛でも先行member除去は行い、空demo group自体は原典どおり残す。 */
    session["groups"][2]["members"] = serde_json::json!([]);
    session
}
