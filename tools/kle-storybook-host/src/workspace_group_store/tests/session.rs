use super::*;
use fixture::{snapshot, with_fixture};

#[test]
fn raw_active_null_and_bad_index_are_not_filtered_or_repaired() -> TestResult {
    for (active, expected) in [(None, Value::Null), (Some(99), Value::from(99))] {
        with_fixture(|fixture| {
            let mut input = snapshot();
            input.raw_active_index = active;
            let report = fixture.literal(&input)?;
            assert!(succeeded(&report, SaveStage::V2Write));
            let settings = read_json(&fixture.store.settings_path)?;
            assert_eq!(
                settings.pointer("/workspace/active_tab_idx"),
                Some(&expected)
            );
            assert_eq!(
                read_json(&fixture.session_path())?.get("active_path"),
                Some(&Value::Null)
            );
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn case_filter_and_duplicate_paths_preserve_order_and_pins_on_disk() -> TestResult {
    with_fixture(|fixture| {
        let input = case_snapshot();
        fixture.literal(&input)?;
        let settings = read_json(&fixture.store.settings_path)?;
        assert_eq!(
            settings.pointer("/workspace/open_tabs"),
            Some(&serde_json::json!([
                "A",
                "katana://lower",
                "Katana:/single",
                "A"
            ]))
        );
        let session = read_json(&fixture.session_path())?;
        assert_case_session(&session)
    })
}

fn assert_case_session(session: &Value) -> TestResult {
    assert_eq!(
        session.get("tabs"),
        Some(&serde_json::json!([
            {"path":"A","pinned":false}, {"path":"katana://lower","pinned":true},
            {"path":"Katana:/single","pinned":false}, {"path":"A","pinned":true}
        ]))
    );
    assert_eq!(session.get("active_path"), Some(&Value::String("A".into())));
    assert_eq!(
        session.get("expanded_directories"),
        Some(&serde_json::json!(["x"]))
    );
    assert_eq!(
        session.get("groups"),
        serde_json::from_str::<Value>(literals::SESSION_AFTER)?.get("groups")
    );
    Ok(())
}

fn case_snapshot() -> RegistryPersistentSnapshot {
    RegistryPersistentSnapshot {
        documents: [
            ("A", false),
            ("Katana://Guide", true),
            ("katana://lower", true),
            ("Katana:/single", false),
            ("A", true),
        ]
        .into_iter()
        .map(|(path, pinned)| PersistentDocument {
            raw_path: path.into(),
            pinned,
        })
        .collect(),
        raw_active_index: Some(4),
    }
}

#[test]
fn empty_registry_still_saves_full_groups_and_null_active() -> TestResult {
    with_fixture(|fixture| {
        fixture.registry = TextDocumentRegistry::new();
        fixture.save()?;
        let settings = read_json(&fixture.store.settings_path)?;
        assert_eq!(
            settings.pointer("/workspace/open_tabs"),
            Some(&serde_json::json!([]))
        );
        assert_eq!(
            settings.pointer("/workspace/active_tab_idx"),
            Some(&Value::Null)
        );
        let session = read_json(&fixture.session_path())?;
        assert_eq!(session.get("tabs"), Some(&serde_json::json!([])));
        assert_eq!(session.get("active_path"), Some(&Value::Null));
        assert_eq!(
            session.get("groups"),
            serde_json::from_str::<Value>(literals::SESSION_AFTER)?.get("groups")
        );
        Ok(())
    })
}
