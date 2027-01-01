use super::action_cases::CASES;
use super::expected::Expected;
use super::support::{Fixture, TestResult, group, with_context};
use super::{close_fixture, expected, literals, stages};
use crate::{GroupLifecycleAction, SaveSkip, TextTabGroups};
use std::fs;

const SENTINEL: &[u8] = b"previous session bytes: not rewritten\n";

#[test]
fn skipped_session_preserves_existing_bytes_for_all_six_actions() -> TestResult {
    for case in CASES {
        for reason in [SaveSkip::NoWorkspace, SaveSkip::TemporaryWorkspace] {
            with_context(|f| {
                close_fixture::prepare_l7(f)?;
                seed_session(f)?;
                if reason == SaveSkip::NoWorkspace {
                    f.workspace.root = None;
                } else {
                    f.workspace.temporary = true;
                }
                stages::skipped(&f.apply(case.action(f))?, reason);
                assert_eq!(fs::read(f.session_path())?, SENTINEL);
                assert_eq!(fs::read_to_string(&f.global_file)?, literals::GLOBAL);
                case.expected(f).assert_memory(f);
                case.expected(f).assert_documents(f, false)?;
                assert_settings(f, &case.expected(f))?;
                case.assert_recent(f);
                Ok(())
            })?;
        }
    }
    Ok(())
}

#[test]
fn unregistered_workspace_writes_only_its_own_session() -> TestResult {
    for case in CASES {
        with_context(|f| {
            close_fixture::prepare_l7(f)?;
            seed_session(f)?;
            f.workspace.root = Some("b".into());
            stages::skipped(&f.apply(case.action(f))?, SaveSkip::UnregisteredWorkspace);
            assert_eq!(fs::read(f.session_path())?, SENTINEL);
            assert_eq!(fs::read_to_string(&f.global_file)?, literals::GLOBAL);
            let expected = case.expected(f);
            expected.assert_memory(f);
            expected.assert_documents(f, false)?;
            assert_settings(f, &expected)?;
            assert_eq!(
                expected::read(&f.path("settings/workspaces/af63df4c8601f1a5.json"))?,
                expected.session()
            );
            case.assert_recent(f);
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn close_records_follow_document_order_not_duplicate_member_order() -> TestResult {
    with_context(|f| {
        f.open(&["A", "B", "C"])?;
        f.select("B")?;
        f.groups = TextTabGroups::new(vec![group("g", &f.members(&["C", "A", "C"]))]);
        stages::success(&f.apply(GroupLifecycleAction::Close { id: "g".into() })?);
        Expected::new(f, &[("B", false)], Some(0), vec![]).assert_all(f)?;
        assert_eq!(
            close_fixture::recent(f),
            vec![(f.path("A"), false), (f.path("C"), false)]
        );
        Ok(())
    })
}

#[test]
fn remove_member_does_not_canonicalize_existing_alias() -> TestResult {
    with_context(|f| {
        f.open(&["A"])?;
        fs::create_dir(f.path("sub"))?;
        let alias = f.path("sub/../A");
        assert_eq!(fs::canonicalize(&alias)?, fs::canonicalize(f.path("A"))?);
        assert_ne!(alias.to_string_lossy(), f.path("A").to_string_lossy());
        let remaining = group("g", &f.members(&["A"]));
        f.groups = TextTabGroups::new(vec![remaining.clone(), group("empty", &[])]);
        stages::success(&f.apply(GroupLifecycleAction::RemoveMember { path: alias })?);
        Expected::new(f, &[("A", false)], Some(0), vec![remaining]).assert_all(f)?;
        assert!(close_fixture::recent(f).is_empty());
        assert_eq!(fs::read_to_string(f.path("A"))?, "A disk");
        Ok(())
    })
}

fn seed_session(f: &Fixture) -> TestResult {
    fs::create_dir_all(f.path("settings/workspaces"))?;
    fs::write(f.session_path(), SENTINEL)?;
    assert_eq!(fs::read(f.session_path())?, SENTINEL);
    Ok(())
}

fn assert_settings(f: &Fixture, expected: &Expected) -> TestResult {
    assert_eq!(
        expected::read(&f.path("settings/settings.json"))?,
        expected.settings()
    );
    assert_eq!(f.error, None);
    Ok(())
}
