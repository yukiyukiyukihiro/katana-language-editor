use super::*;

#[test]
fn collect_fn_names_parses_fn_styles() {
    let src = "fn foo() {}\npub async fn bar<B>() {}\npub fn baz() {}\n";
    let names = SourceInventoryRepo::collect_fn_names(src);
    assert!(names.contains(&"foo".to_string()));
    assert!(names.contains(&"bar".to_string()));
    assert!(names.contains(&"baz".to_string()));
}

#[test]
fn retains_legacy_inventory_helpers_only_for_regression_tests() {
    let _ = SourceInventoryRepo::collect_expected_inventory(Path::new("/"));
    assert!(!INVENTORY_DIRECTORIES.is_empty());
    assert!(!INVENTORY_FILES.is_empty());
}

#[test]
fn resolves_relative_katana_repo_from_workspace_root() -> Result<(), String> {
    let workspace_root = workspace_root()?;
    let actual = resolve_katana_repo_from(&workspace_root, Some(Path::new("../katana")));
    assert_eq!(actual, workspace_root.join("../katana"));
    Ok(())
}

#[test]
fn expected_inventory_includes_required_out_of_directory_files() {
    assert!(INVENTORY_FILES.contains(&"crates/katana-ui/src/views/top_bar/search.rs"));
    assert!(
        !INVENTORY_FILES
            .contains(&"crates/katana-ui/tests/integration/editor/kle_downstream_adapter.rs")
    );
    assert!(INVENTORY_FILES.contains(&"crates/katana-ui/src/app/action/clipboard_image.rs"));
    assert!(INVENTORY_FILES.contains(&"crates/katana-ui/src/state/shortcut_context.rs"));
}

fn resolve_katana_repo_from(workspace_root: &Path, configured_repo: Option<&Path>) -> PathBuf {
    let Some(path) = configured_repo else {
        return workspace_root.join("../katana");
    };
    if path.is_absolute() {
        return path.to_path_buf();
    }
    workspace_root.join(path)
}
