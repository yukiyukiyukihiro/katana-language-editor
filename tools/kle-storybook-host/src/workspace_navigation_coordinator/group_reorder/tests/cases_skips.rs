use super::{TestResult, expected, filesystem, fixture::with_fixture, model, runner, stages};
use crate::{CallerOwnedDocuments, SaveSkip, TextReorderOutcome as Outcome};
use serde_json::json;
use std::fs;

#[test]
fn j11_no_workspace_and_temporary_save_only_settings_for_move_and_skip() -> TestResult {
    for temporary in [false, true] {
        for valid in [false, true] {
            run_workspace_skip_case(temporary, valid)?;
        }
    }
    Ok(())
}

fn run_workspace_skip_case(temporary: bool, valid: bool) -> TestResult {
    with_fixture(|f| {
        prepare_workspace_skip_case(f, temporary)?;
        let expected = skip_expected(f, valid);
        let [settings, global, session] = f.destinations();
        let old = skipped_workspace_files(f)?;
        let report = runner::run(
            f,
            if valid { 1 } else { 3 },
            if valid { 3 } else { 0 },
            None,
            if valid {
                Outcome::MoveProcessed
            } else {
                Outcome::InvalidDifferentPositionSkipped
            },
        )?;
        stages::skipped(&report.persistence?, workspace_skip_reason(temporary));
        assert_workspace_skip_saved(f, expected, settings, global, session, old)
    })
}

fn prepare_workspace_skip_case(f: &mut super::fixture::Fixture, temporary: bool) -> TestResult {
    f.b0()?;
    if temporary {
        f.workspace.temporary = true;
    } else {
        f.workspace.root = None;
    }
    Ok(())
}

fn skip_expected(f: &super::fixture::Fixture, valid: bool) -> expected::Expected {
    if valid {
        model::moved(f)
    } else {
        model::skipped(f)
    }
}

fn skipped_workspace_files(f: &super::fixture::Fixture) -> TestResult<(Vec<u8>, Vec<u8>)> {
    let [_, global, session] = f.destinations();
    Ok((fs::read(global)?, fs::read(session)?))
}

fn workspace_skip_reason(temporary: bool) -> SaveSkip {
    if temporary {
        SaveSkip::TemporaryWorkspace
    } else {
        SaveSkip::NoWorkspace
    }
}

fn assert_workspace_skip_saved(
    f: &super::fixture::Fixture,
    expected: expected::Expected,
    settings: std::path::PathBuf,
    global: std::path::PathBuf,
    session: std::path::PathBuf,
    old: (Vec<u8>, Vec<u8>),
) -> TestResult {
    assert_eq!(filesystem::read_json(&settings)?, expected.settings());
    assert_eq!(f.documents.settings(), expected.settings());
    assert_eq!(f.documents.global(), expected::global(false)?);
    assert_eq!((fs::read(&global)?, fs::read(&session)?), old);
    assert_eq!(f.error, None);
    expected.assert_memory(f);
    expected::assert_preserved(f)
}

#[test]
fn j11_unregistered_global_stays_unchanged_while_v2_is_saved() -> TestResult {
    for valid in [false, true] {
        run_unregistered_global_case(valid)?;
    }
    Ok(())
}

fn run_unregistered_global_case(valid: bool) -> TestResult {
    with_fixture(|f| {
        f.b0()?;
        let global = prepare_unregistered_global(f)?;
        let old = fs::read(f.destinations()[1].clone())?;
        let expected = skip_expected(f, valid);
        let report = runner::run(
            f,
            if valid { 1 } else { 3 },
            if valid { 3 } else { 0 },
            None,
            if valid {
                Outcome::MoveProcessed
            } else {
                Outcome::InvalidDifferentPositionSkipped
            },
        )?;
        stages::skipped(&report.persistence?, SaveSkip::UnregisteredWorkspace);
        assert_unregistered_global_saved(f, expected, global, old)
    })
}

fn prepare_unregistered_global(f: &mut super::fixture::Fixture) -> TestResult<serde_json::Value> {
    let mut global = expected::global(false)?;
    global["open_workspace_tabs"] = json!(["/keep"]);
    f.documents =
        CallerOwnedDocuments::try_from_complete_documents(f.documents.settings(), global.clone())?;
    fs::write(
        f.destinations()[1].clone(),
        serde_json::to_vec_pretty(&global)?,
    )?;
    Ok(global)
}

fn assert_unregistered_global_saved(
    f: &super::fixture::Fixture,
    expected: expected::Expected,
    global: serde_json::Value,
    old: Vec<u8>,
) -> TestResult {
    let [settings, global_path, session] = f.destinations();
    assert_eq!(filesystem::read_json(&settings)?, expected.settings());
    assert_eq!(filesystem::read_json(&session)?, expected.session());
    assert_eq!(f.documents.settings(), expected.settings());
    assert_eq!(f.documents.global(), global);
    assert_eq!(fs::read(global_path)?, old);
    assert_eq!(f.error, None);
    expected.assert_memory(f);
    Ok(())
}

#[test]
fn j11_skipped_destinations_remain_absent_not_created() -> TestResult {
    with_fixture(|f| {
        f.b0()?;
        f.workspace.root = None;
        let [settings, global, session] = f.destinations();
        fs::remove_file(&global)?;
        fs::remove_file(&session)?;
        let expected = model::moved(f);
        let report = runner::run(f, 1, 3, None, Outcome::MoveProcessed)?;
        stages::skipped(&report.persistence?, SaveSkip::NoWorkspace);
        assert_eq!(filesystem::read_json(&settings)?, expected.settings());
        assert!(!global.exists());
        assert!(!session.exists());
        assert_eq!(f.documents.global(), expected::global(false)?);
        expected.assert_memory(f);
        Ok(())
    })
}
