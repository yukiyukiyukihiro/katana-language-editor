use super::{
    DocumentSelectionOutcome, TestResult, disk, expected, helpers, read, stages, with_fixture,
};
use std::fs;

#[test]
fn d03_d20_d21_settings_document_proves_save0_precedes_load_then_append_save() -> TestResult {
    with_fixture(|f| {
        let old = f.seed_active()?;
        let settings = f.path("settings/settings.json");
        let tail = f.path("tail.md");
        let report = f.c_add("unknown", vec![settings.clone(), tail.clone()], false);
        stages::success(&report.save_before_open?);
        assert_eq!(report.to_open, vec![settings.clone(), tail.clone()]);
        assert_eq!(report.enqueued, vec![tail.clone()]);
        let first = report.first.ok_or("first missing")?;
        assert!(matches!(
            first.outcome,
            DocumentSelectionOutcome::OpenedText
        ));
        stages::success(&first.append_save.ok_or("append save missing")??);
        let body: serde_json::Value =
            serde_json::from_str(&f.nav.active_host().ok_or("host")?.state().text)?;
        assert_eq!(
            body,
            expected::settings(std::slice::from_ref(&old), Some(0))
        );
        let tabs = [(old, false), (settings.clone(), false)];
        helpers::all(f, &tabs, Some(1), &expected::ancestors(&settings))?;
        assert_ne!(read(&settings)?, body);
        assert_eq!(helpers::pending(f), vec![tail]);
        assert!(f.nav.search_modal_open());
        assert!(!first.unavailable.is_empty());
        Ok(())
    })
}

#[test]
fn d04_d06_missing_directory_invalid_first_never_aborts_duplicate_rest() -> TestResult {
    for name in ["missing.md", "directory.md", "invalid.md"] {
        with_fixture(|f| {
            let old = f.seed_active()?;
            fs::create_dir(f.path("directory.md"))?;
            let invalid = f.write("invalid.md", &[255, 254])?;
            let bad = f.path(name);
            let tail = f.path("tail.md");
            let report = f.c_add(
                "unknown",
                vec![bad.clone(), bad.clone(), tail.clone()],
                false,
            );
            stages::success(&report.save_before_open?);
            let first = report.first.ok_or("first")?;
            super::status::markers(&first, false);
            assert!(matches!(
                first.outcome,
                DocumentSelectionOutcome::ForegroundLoadFailed(_error)
            ));
            assert!(first.append_save.is_none());
            assert_eq!(helpers::pending(f), vec![bad.clone(), tail]);
            failed_first_state(f, old)?;
            assert_eq!(fs::read(invalid)?, [255, 254]);
            assert!(f.workspace.expanded_directories.contains(f.root.as_path()));
            Ok(())
        })?;
    }
    Ok(())
}

fn failed_first_state(f: &super::BFixture, old: std::path::PathBuf) -> TestResult {
    assert_eq!(f.nav.active_path(), Some(old.as_path()));
    assert_eq!(f.nav.scroll_to_line(), Some(37));
    assert_eq!(f.nav.open_count(), 1);
    helpers::all(f, &[(old, false)], Some(0), &["x".into()])
}

#[test]
fn d02_empty_and_existing_only_still_save_without_dispatch_or_queue_change() -> TestResult {
    with_fixture(|f| {
        let old = f.seed_active()?;
        for paths in [vec![], vec![old.clone(), old.clone()]] {
            let report = f.c_add("unknown", paths, true);
            stages::success(&report.save_before_open?);
            assert!(report.first.is_none());
            assert!(report.to_open.is_empty());
            assert!(report.enqueued.is_empty());
            helpers::all(f, &[(old.clone(), false)], Some(0), &["x".into()])?;
        }
        let before = disk(f)?;
        let poll = f.c_poll(false);
        assert!(!poll.repaint_required);
        assert!(poll.popped.is_none());
        assert!(poll.selection.is_none());
        assert_eq!(disk(f)?, before);
        Ok(())
    })
}
