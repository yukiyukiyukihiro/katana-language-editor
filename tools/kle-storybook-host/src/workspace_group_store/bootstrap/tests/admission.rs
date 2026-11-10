use super::{TestResult, fixture::Fixture};
use crate::{CallerOwnedDocuments, WorkspaceBootstrap, WorkspaceBootstrapError};
use serde_json::{Value, json};

#[test]
fn d3_missing_or_invalid_explicit_bootstrap_settings_rejected() -> TestResult {
    for key in [
        "restore_session",
        "open_workspace_in_tabs",
        "last_workspace",
    ] {
        for remove in [false, true] {
            let mut f = Fixture::new()?;
            if remove {
                f.settings["workspace"]
                    .as_object_mut()
                    .ok_or("workspace")?
                    .remove(key);
            } else {
                f.settings["workspace"][key] = json!({"invalid":"shape"});
            }
            assert!(matches!(
                WorkspaceBootstrap::restore(f.input()?),
                Err(WorkspaceBootstrapError::Admission(_))
            ));
            assert!(!f.directory.path().join("settings.json").exists());
            assert!(!f.directory.path().join("global.json").exists());
        }
    }
    Ok(())
}

#[test]
fn d3_invalid_caller_and_empty_root_do_not_generate_defaults() -> TestResult {
    let f = Fixture::new()?;
    assert!(
        CallerOwnedDocuments::try_from_complete_documents(Value::Null, f.global.clone()).is_err()
    );
    assert!(
        CallerOwnedDocuments::try_from_complete_documents(f.settings.clone(), json!({})).is_err()
    );
    for root in [None, Some(std::path::PathBuf::new())] {
        let mut input = f.input()?;
        input.workspace.root = root;
        assert!(matches!(
            WorkspaceBootstrap::restore(input),
            Err(WorkspaceBootstrapError::MissingRoot)
        ));
    }
    assert!(!f.directory.path().join("settings.json").exists());
    Ok(())
}
