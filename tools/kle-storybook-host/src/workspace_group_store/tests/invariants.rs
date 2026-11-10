use super::*;
use fixture::with_fixture;
use katana_language_editor::editing::{ByteSelection, EditTransaction};
use std::rc::Rc;

#[test]
fn public_entry_uses_same_registry_without_changing_any_document_state() -> TestResult {
    with_fixture(|fixture| {
        seed(fixture)?;
        let host = fixture.registry.active_host().ok_or("active host")?.clone();
        let shared = host.shared();
        let effect = host.effect_error_slot();
        let before = host.state();
        let before_revisions = revisions(&host);
        let snapshot = fixture.registry.persistent_snapshot();
        let before_recent = recent(&fixture.registry);
        let report = fixture.save()?;
        assert_public_save_values(fixture)?;
        let after_host = fixture.registry.active_host().ok_or("active host")?;
        assert!(succeeded(&report, SaveStage::V2Write));
        assert_eq!(fixture.registry.persistent_snapshot(), snapshot);
        assert_eq!(before_recent, recent(&fixture.registry));
        assert_eq!(after_host.state(), before);
        assert_eq!(before_revisions, revisions(&host));
        assert!(Rc::ptr_eq(&shared, &after_host.shared()));
        assert!(Rc::ptr_eq(&effect, &after_host.effect_error_slot()));
        assert_eq!(
            host.last_effect_error().as_deref(),
            Some("unchanged effect")
        );
        assert_eq!(fs::read(fixture.root.join("A"))?, b"A disk");
        assert_eq!(fs::read(fixture.root.join("B"))?, b"B disk");
        Ok(())
    })
}

fn seed(fixture: &mut fixture::Fixture) -> TestResult {
    assert!(fixture.registry.force_close(0).is_some());
    fixture
        .registry
        .activate_text(&fixture.root.join("A"), false)?;
    assert_eq!(fixture.registry.toggle_pin(0), Some(true));
    let host = fixture.registry.active_host().ok_or("active host")?;
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    let selection = ByteSelection::new(2, 1);
    let transaction = EditTransaction::new(state.snapshot(), "changed text", selection)?;
    state.apply_transaction(transaction)?;
    state.pending_save_revision = Some(77);
    state.latest_projection_revision = 9;
    *host.effect_error_slot().borrow_mut() = Some("unchanged effect".into());
    Ok(())
}

fn revisions(host: &crate::FunctionalEditorHost) -> (u64, Option<u64>, u64) {
    let shared = host.shared();
    let state = shared.borrow();
    (
        state.saved_revision,
        state.pending_save_revision,
        state.latest_projection_revision,
    )
}

fn recent(registry: &TextDocumentRegistry) -> Vec<(PathBuf, bool)> {
    registry
        .recently_closed()
        .map(|(path, pin)| (path.to_owned(), pin))
        .collect()
}

fn assert_public_save_values(fixture: &fixture::Fixture) -> TestResult {
    let first = fixture.root.join("A");
    let second = fixture.root.join("B");
    let mut settings: Value = serde_json::from_str(literals::SETTINGS_AFTER)?;
    settings["workspace"]["open_tabs"] = serde_json::json!([second, first]);
    settings["workspace"]["active_tab_idx"] = serde_json::json!(1);
    let mut session: Value = serde_json::from_str(literals::SESSION_AFTER)?;
    session["tabs"] = serde_json::json!([
        {"path": second, "pinned": true},
        {"path": first, "pinned": false}
    ]);
    session["active_path"] = serde_json::json!(first);
    assert_eq!(read_json(&fixture.store.settings_path)?, settings);
    assert_eq!(read_json(&fixture.session_path())?, session);
    Ok(())
}
