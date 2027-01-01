use super::super::{DocumentSelectionOutcome, SelectionIntent};
use super::{
    snapshot::Snapshot,
    support::{TestResult, with_fixture},
};
use crate::{Activation, WorkspaceContentHit, WorkspaceViewMode};
use std::fs;

#[test]
fn d17_d18_t3_filename_missing_preserves_modal_for_loaded_and_unloaded() -> TestResult {
    with_fixture(|f| {
        let loaded = f.seed_active()?;
        fs::remove_file(&loaded)?;
        let missing = f.path("placeholder.md");
        f.nav.registry.append_unloaded(&missing);
        let before = Snapshot::capture(f);
        for path in [&loaded, &missing] {
            assert_eq!(f.nav.select_filename(path, true)?, Activation::Missing);
            before.unchanged(f)?;
        }
        let report = f.select(&loaded, SelectionIntent::Foreground, true);
        assert!(matches!(
            report.outcome,
            DocumentSelectionOutcome::ReusedText
        ));
        assert!(f.nav.search_modal_open());
        let report = f.select(&missing, SelectionIntent::Foreground, false);
        assert!(matches!(
            report.outcome,
            DocumentSelectionOutcome::RetainedUnloaded(_error)
        ));
        assert!(f.nav.search_modal_open());
        Ok(())
    })
}

#[test]
fn d18_t3_filename_actual_attempt_closes_modal_on_success_and_error() -> TestResult {
    with_fixture(|f| {
        f.seed_active()?;
        let path = f.write("good.md", b"good")?;
        assert_eq!(f.nav.select_filename(&path, false)?, Activation::Opened);
        assert!(!f.nav.search_modal_open());
        f.nav.set_search_modal_open(true);
        let bad = f.write("bad.md", &[0xff])?;
        let old = f.nav.active_path().ok_or("active")?.to_owned();
        assert!(f.nav.select_filename(&bad, false).is_err());
        assert!(!f.nav.search_modal_open());
        assert_eq!(f.nav.active_path(), Some(old.as_path()));
        assert_eq!(f.nav.scroll_to_line(), None);
        Ok(())
    })
}

#[test]
fn d18_t3_markdown_error_still_sets_codeonly_jump_and_closes_modal() -> TestResult {
    with_fixture(|f| {
        let active = f.seed_active()?;
        f.nav.set_active_view_mode(WorkspaceViewMode::PreviewOnly);
        let hit = WorkspaceContentHit {
            path: f.path("missing.md"),
            line_index: 19,
            byte_range: 2..4,
            snippet: "missing".into(),
        };
        assert!(f.nav.select_markdown_hit(&hit, false).is_err());
        assert_eq!(f.nav.active_path(), Some(active.as_path()));
        assert!(!f.nav.search_modal_open());
        assert_eq!(f.nav.active_view_mode(), WorkspaceViewMode::CodeOnly);
        assert_eq!(f.nav.scroll_to_line(), Some(19));
        Ok(())
    })
}
