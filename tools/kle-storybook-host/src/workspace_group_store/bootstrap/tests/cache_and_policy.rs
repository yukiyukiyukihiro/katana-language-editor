use super::super::source::cache_key;
use super::{TestResult, fixture::Fixture};
use crate::{ActiveDocumentView, BootstrapEvent, WorkspaceBootstrap};
use std::fs;

#[test]
fn d3_valid_temporary_cache_migrates_raw_bytes_without_final_typed_rewrite() -> TestResult {
    let f = Fixture::new()?;
    let raw = format!("  {}\n", f.v2());
    let mut input = f.input()?;
    input.workspace.temporary = true;
    input
        .persistent_snapshot
        .push((cache_key(&f.root), raw.clone()));
    let output = WorkspaceBootstrap::restore(input)?;
    assert_eq!(
        fs::read_to_string(f.store().workspace_state_path(&f.root)?)?,
        raw
    );
    assert_eq!(output.owner.view().documents.len(), 3);
    assert!(
        output
            .owner
            .view()
            .workspace
            .expanded_directories
            .contains(std::path::Path::new("v2-expanded"))
    );
    Ok(())
}

#[test]
fn d3_valid_primary_ignores_bad_cache_and_policy_reaches_only_loaded_host() -> TestResult {
    for read_only in [false, true] {
        let f = Fixture::new()?;
        f.state(&f.legacy(None).to_string())?;
        let mut input = f.input()?;
        input.policy.read_only = read_only;
        input
            .persistent_snapshot
            .push((cache_key(&f.root), "broken-cache".into()));
        let output = WorkspaceBootstrap::restore(input)?;
        assert!(
            !output
                .report
                .events
                .iter()
                .any(|e| matches!(e, BootstrapEvent::CacheMigration(_)))
        );
        match output.owner.view().active {
            ActiveDocumentView::Text { state, .. } => assert_eq!(state.read_only, read_only),
            other => return Err(format!("not loaded: {other:?}").into()),
        }
        assert_eq!(fs::read_to_string(&f.a)?, "alpha\n");
        assert_eq!(fs::read_to_string(&f.b)?, "beta\n");
    }
    Ok(())
}
