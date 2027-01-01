use super::{TestResult, fixture::Fixture};
use crate::{BootstrapEvent, BootstrapSource, CallerOwnedDocuments, WorkspaceBootstrap};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct NormalCase {
    tabs: Value,
    active: Value,
    in_tabs: bool,
    expected: Value,
}

const NORMAL_CASES: &str = r#"[
 {"tabs":["ROOT","/keep","ROOT"],"active":"/keep","in_tabs":false,"expected":["ROOT","/keep","ROOT"]},
 {"tabs":["/old","/keep"],"active":"/old","in_tabs":true,"expected":["/old","/keep","ROOT"]},
 {"tabs":["/keep","/old","/old"],"active":"/old","in_tabs":false,"expected":["/keep","ROOT","/old"]},
 {"tabs":["/keep","/old"],"active":"/absent","in_tabs":false,"expected":["ROOT","/old"]},
 {"tabs":[],"active":null,"in_tabs":false,"expected":["ROOT"]}
]"#;

#[test]
fn d3_normal_registration_existing_append_replace_and_last_workspace() -> TestResult {
    for NormalCase {
        tabs,
        active,
        in_tabs,
        expected,
    } in serde_json::from_str::<Vec<NormalCase>>(NORMAL_CASES)?
    {
        let mut f = Fixture::new()?;
        f.global["open_workspace_tabs"] = paths(tabs, &f);
        f.global["active_workspace"] = active;
        f.settings["workspace"]["open_workspace_in_tabs"] = json!(in_tabs);
        f.settings["workspace"]["last_workspace"] = Value::Null;
        let output = WorkspaceBootstrap::restore(f.input()?)?;
        assert_eq!(
            output.owner.view().settings.global()["open_workspace_tabs"],
            paths(expected, &f)
        );
        assert_registered(&output, &f);
        assert_eq!(
            f.disk("settings.json")?["workspace"]["last_workspace"],
            json!(f.root)
        );
    }
    Ok(())
}

fn assert_registered(output: &crate::WorkspaceBootstrap, f: &Fixture) {
    let documents = output.owner.view().settings;
    assert_eq!(documents.global()["active_workspace"], json!(f.root));
    assert_eq!(
        documents.settings()["workspace"]["last_workspace"],
        json!(f.root)
    );
}

fn paths(value: Value, f: &Fixture) -> Value {
    match value {
        Value::Array(paths) => Value::Array(
            paths
                .into_iter()
                .map(|p| if p == "ROOT" { json!(f.root) } else { p })
                .collect(),
        ),
        other => other,
    }
}

#[test]
fn d3_temporary_removes_all_refs_and_last_only_when_equal() -> TestResult {
    for matching in [false, true] {
        let mut f = Fixture::new()?;
        f.global["persisted"] = json!([f.root, "/keep", f.root]);
        f.global["histories"] = json!([f.root, "/old", f.root]);
        f.global["open_workspace_tabs"] = json!([f.root, "/keep", f.root]);
        f.global["active_workspace"] = json!(f.root);
        if matching {
            f.settings["workspace"]["last_workspace"] = json!(f.root);
        }
        let mut input = f.input()?;
        input.workspace.temporary = true;
        let output = WorkspaceBootstrap::restore(input)?;
        let global = output.owner.view().settings.global();
        assert_eq!(global["persisted"], json!(["/keep"]));
        assert_eq!(global["histories"], json!(["/old"]));
        assert_eq!(global["open_workspace_tabs"], json!(["/keep"]));
        assert_eq!(global["active_workspace"], json!("/keep"));
        assert_eq!(
            output.owner.view().settings.settings()["workspace"]["last_workspace"],
            if matching { Value::Null } else { json!("/old") }
        );
        assert_eq!(f.disk("global.json")?, global);
    }
    Ok(())
}

#[test]
fn d3_normal_last_update_allows_next_legacy_settings_restore() -> TestResult {
    let mut f = Fixture::new()?;
    f.settings["workspace"]["open_tabs"] = json!([f.b, f.a]);
    let legacy_bytes = f.legacy(None).to_string();
    f.state(&legacy_bytes)?;
    let output = WorkspaceBootstrap::restore(f.input()?)?;
    assert_eq!(
        std::fs::read(f.store().workspace_state_path(&f.root)?)?,
        legacy_bytes.as_bytes()
    );
    let mut next = f.input()?;
    next.documents = CallerOwnedDocuments::try_from_complete_documents(
        f.disk("settings.json")?,
        f.disk("global.json")?,
    )?;
    next.store = crate::AppGroupStore::new(
        f.directory.path().join("next/settings.json"),
        f.directory.path().join("next/global.json"),
    );
    let next = WorkspaceBootstrap::restore(next)?;
    assert_next_legacy(&next, &f);
    assert_eq!(
        output.owner.view().settings.settings()["workspace"]["last_workspace"],
        json!(f.root)
    );
    Ok(())
}

fn assert_next_legacy(next: &crate::WorkspaceBootstrap, f: &Fixture) {
    assert!(
        next.report
            .events
            .iter()
            .any(|e| matches!(e, BootstrapEvent::Source(BootstrapSource::Settings)))
    );
    assert_eq!(
        next.owner
            .view()
            .documents
            .iter()
            .map(|d| (&d.path, d.loaded))
            .collect::<Vec<_>>(),
        vec![(&f.b, true), (&f.a, false)]
    );
}

#[test]
fn d3_temporary_keeps_other_active_and_empty_refs_become_null() -> TestResult {
    for other in [false, true] {
        let mut f = Fixture::new()?;
        f.global["open_workspace_tabs"] = json!([f.root, f.root]);
        f.global["active_workspace"] = if other {
            json!("/elsewhere")
        } else {
            json!(f.root)
        };
        let mut input = f.input()?;
        input.workspace.temporary = true;
        let output = WorkspaceBootstrap::restore(input)?;
        assert_eq!(
            output.owner.view().settings.global()["open_workspace_tabs"],
            json!([])
        );
        assert_eq!(
            output.owner.view().settings.global()["active_workspace"],
            if other {
                json!("/elsewhere")
            } else {
                Value::Null
            }
        );
    }
    Ok(())
}
