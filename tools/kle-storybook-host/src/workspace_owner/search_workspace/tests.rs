use crate::{WorkspaceScanOptions, WorkspaceSearchEntry};
use serde_json::json;
use std::fs;

mod fixture;
use fixture::owner;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

#[test]
fn settings_select_extensions_excludes_ignored_directories_and_depth() -> TestResult {
    let directory = tempfile::tempdir()?;
    let root = directory.path();
    fixture::write(root, ["a.rs", "b.md", "LICENSE", "note"])?;
    fs::create_dir_all(root.join("skip"))?;
    fs::write(root.join("skip/hidden.md"), "x")?;
    fs::create_dir_all(root.join("one/two"))?;
    fs::write(root.join("one/visible.rs"), "x")?;
    fs::write(root.join("one/two/deep.rs"), "x")?;
    let settings = json!({"workspace": {
        "open_tabs": [], "active_tab_idx": 0,
        "visible_extensions": ["rs", ""], "extensionless_excludes": ["note"],
        "ignored_directories": ["skip"], "max_depth": 2
    }, "opaque": {"nested": ["preserve", {"revision": 7}]}, "behavior": {"confirm_close_dirty_tab": true}});
    let owner = owner(root, settings.clone())?;
    let snapshot = owner.scan_search_workspace()?.ok_or("snapshot")?;
    let files = files(&snapshot.tree);
    assert!(files.iter().any(|path| path.ends_with("a.rs")));
    assert!(files.iter().any(|path| path.ends_with("visible.rs")));
    assert!(files.iter().any(|path| path.ends_with("LICENSE")));
    assert!(!files.iter().any(|path| path.ends_with("note")));
    assert!(!files.iter().any(|path| path.ends_with("b.md")));
    assert!(!files.iter().any(|path| path.ends_with("hidden.md")));
    assert!(!files.iter().any(|path| path.ends_with("deep.rs")));
    assert_eq!(owner.view().settings.settings(), settings);
    Ok(())
}

fn files(tree: &[WorkspaceSearchEntry]) -> Vec<std::path::PathBuf> {
    let mut result = Vec::new();
    for entry in tree {
        match entry {
            WorkspaceSearchEntry::File(path) => result.push(path.clone()),
            WorkspaceSearchEntry::Directory { children, .. } => result.extend(files(children)),
        }
    }
    result
}
#[test]
fn omitted_configuration_uses_scan_defaults() -> TestResult {
    let directory = tempfile::tempdir()?;
    fixture::write(directory.path(), ["visible.md", "hidden.rs", "LICENSE"])?;
    let owner = owner(directory.path(), json!({"workspace": {"open_tabs": []}}))?;
    let snapshot = owner.scan_search_workspace()?.ok_or("snapshot")?;
    assert!(snapshot.tree.iter().any(
        |entry| matches!(entry, WorkspaceSearchEntry::File(path) if path.ends_with("visible.md"))
    ));
    assert!(!format!("{:?}", snapshot.tree).contains("hidden.rs"));
    assert!(!format!("{:?}", snapshot.tree).contains("LICENSE"));
    assert_eq!(WorkspaceScanOptions::default().max_depth, 10);
    Ok(())
}

#[test]
fn invalid_null_and_wrong_configuration_types_are_typed_errors() -> TestResult {
    let directory = tempfile::tempdir()?;
    let error = fixture::owner(directory.path(), json!({"workspace": null}))
        .err()
        .ok_or("null workspace must fail admission")?;
    assert!(matches!(
        error.downcast_ref::<crate::DocumentAdmissionError>(),
        Some(crate::DocumentAdmissionError::InvalidShape {
            path: "settings.workspace",
            expected: "object"
        })
    ));
    for value in [
        json!({"workspace": {"max_depth": "deep"}}),
        json!({"workspace": {"visible_extensions": null}}),
    ] {
        let owner = owner(directory.path(), value)?;
        assert!(matches!(
            owner.scan_search_workspace(),
            Err(crate::WorkspaceScanSetupError::Configuration(_))
        ));
    }
    Ok(())
}

#[test]
fn missing_root_is_typed_io_error_and_no_workspace_is_none() -> TestResult {
    let directory = tempfile::tempdir()?;
    let missing = directory.path().join("missing");
    let owner = owner(&missing, json!({"workspace": {}}))?;
    match owner.scan_search_workspace() {
        Err(crate::WorkspaceScanSetupError::UnreadableRoot { path, source }) => {
            assert_eq!(path, missing);
            assert_eq!(source.kind(), std::io::ErrorKind::NotFound);
        }
        _ => return Err("expected typed root IO error".into()),
    }
    assert!(
        fixture::owner_without_root(directory.path())?
            .scan_search_workspace()?
            .is_none()
    );
    Ok(())
}
