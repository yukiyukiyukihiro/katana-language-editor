use super::cache_separator_literals::{CASES, CacheKeyCase};
use super::{TestResult, fixture::Fixture, literals};
use crate::{ActiveDocumentView, BootstrapEvent, BootstrapParse, BootstrapSource};
use crate::{
    SaveOutcome, SaveStage, WorkspaceAppOwner, WorkspaceBootstrap, WorkspaceBootstrapReport,
};
use serde_json::{Value, json};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const RESTORED_TEXT: &str = "caller cache restored\n";
const ACTIVE_SLOT: usize = 0;

#[test]
fn d3_f1_real_cache_lookup_uses_caller_literal_keys_and_preserves_unknowns() -> TestResult {
    for case in CASES {
        run_case(case)?;
    }
    Ok(())
}

fn run_case(case: &CacheKeyCase) -> TestResult {
    let f = Fixture::new()?;
    let root = PathBuf::from(format!("{}{}", f.root.display(), case.fs_suffix));
    fs::create_dir_all(&root)?;
    let document = root.join("restored.md");
    fs::write(&document, RESTORED_TEXT)?;
    let state = f.store().workspace_state_path(&root)?;
    assert!(!state.exists());
    let raw = raw_session(&document);
    let mut input = f.input()?;
    input.workspace.root = Some(root);
    input.workspace.temporary = true;
    let key = format!("workspace_tabs:{}{}", f.root.display(), case.cache_tail);
    input.persistent_snapshot = vec![
        ("unrelated-key".into(), "bad".into()),
        (key.clone(), raw.clone()),
        (key, "bad-duplicate".into()),
    ];
    let output = WorkspaceBootstrap::restore(input)?;
    assert_report(&output.report, &state)?;
    assert_loaded(&output.owner, &document)?;
    assert_eq!(fs::read_to_string(&state)?, raw, "{}", case.name);
    assert_saved(&f, &output.owner)?;
    assert_eq!(fs::read_to_string(&document)?, RESTORED_TEXT);
    Ok(())
}

fn raw_session(document: &Path) -> String {
    let value = json!({"version":2,"tabs":[{"path":document,"pinned":true}],
        "active_path":document,"expanded_directories":["cache-literal"],"groups":[],
        "future_session":{"opaque":[null,false,"keep"]}});
    format!(" \n{value}\n")
}

fn assert_report(report: &WorkspaceBootstrapReport, state: &Path) -> TestResult {
    let events = &report.events;
    assert!(
        matches!(events.first(),Some(BootstrapEvent::StateRead { path, result: Err(error) })
        if path == state && error.kind() == ErrorKind::NotFound)
    );
    assert!(matches!(
        events.get(1),
        Some(BootstrapEvent::Source(BootstrapSource::Cache))
    ));
    assert_migration(report)?;
    assert!(matches!(
        events.get(3),
        Some(BootstrapEvent::Parse(BootstrapParse::V2))
    ));
    assert!(!events.iter().any(|e| matches!(
        e,
        BootstrapEvent::Source(BootstrapSource::Settings | BootstrapSource::Empty)
    )));
    Ok(())
}

fn assert_migration(report: &WorkspaceBootstrapReport) -> TestResult {
    let migration = match report.events.get(2) {
        Some(BootstrapEvent::CacheMigration(saved)) => saved,
        _ => return Err("migration missing before parse".into()),
    };
    assert_eq!(
        migration
            .attempts
            .iter()
            .map(|a| a.stage)
            .collect::<Vec<_>>(),
        vec![SaveStage::V2PrepareDir, SaveStage::V2Write]
    );
    assert!(
        migration
            .attempts
            .iter()
            .all(|a| matches!(&a.outcome, SaveOutcome::Succeeded))
    );
    Ok(())
}

fn assert_loaded(owner: &WorkspaceAppOwner, document: &Path) -> TestResult {
    let view = owner.view();
    assert_eq!(view.raw_active_index, Some(ACTIVE_SLOT));
    assert_eq!(view.documents.len(), 1);
    assert_eq!(view.documents[ACTIVE_SLOT].path, document);
    assert!(view.documents[ACTIVE_SLOT].loaded);
    assert!(view.documents[ACTIVE_SLOT].pinned);
    match view.active {
        ActiveDocumentView::Text { path, state } => {
            assert_eq!(path, document);
            assert_eq!(state.text, RESTORED_TEXT);
            assert!(state.read_only);
            assert!(!state.dirty);
        }
        other => return Err(format!("not loaded: {other:?}").into()),
    }
    Ok(())
}

fn assert_saved(f: &Fixture, owner: &WorkspaceAppOwner) -> TestResult {
    let expected = expected_settings();
    let global: Value = serde_json::from_str(literals::GLOBAL)?;
    assert_eq!(owner.view().settings.settings(), expected);
    assert_eq!(f.disk("settings.json")?, expected);
    assert_eq!(owner.view().settings.global(), global);
    assert_eq!(f.disk("global.json")?, global);
    Ok(())
}

fn expected_settings() -> Value {
    json!({"version":"complete-caller",
        "workspace":{"restore_session":true,"open_workspace_in_tabs":false,
            "last_workspace":"/old","open_tabs":[],"active_tab_idx":null,
            "future_workspace":{"nested":[null,true,17]}},
        "editor":{"future_editor":[false,{"opaque":"kept"}]},
        "future_root":{"empty":{},"list":[1,null,"keep"]}})
}
