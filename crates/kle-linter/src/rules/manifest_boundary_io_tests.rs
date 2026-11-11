use super::super::ManifestBoundaryRule;
use super::super::manifest_storybook_host::ManifestStorybookHostBoundary;
use super::Fixture;
use std::io;

#[test]
fn neutral_core_rejects_clipboard_backend_dependencies_in_every_scope() -> io::Result<()> {
    let fixture = Fixture::new()?;
    fixture.write(
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/katana-language-editor\"]\n[workspace.dependencies]\nclipboard-backend = { package = \"arboard\", version = \"3\" }\ndev-dialog = { package = \"native_dialog\", version = \"0.7\" }\nbuild-clipboard = { package = \"clipboard_rs\", version = \"0.2\" }\ntarget-dialog = { package = \"rfd\", version = \"0.15\" }\n",
    )?;
    let manifest = fixture.write(
        "crates/katana-language-editor/Cargo.toml",
        "[dependencies]\nclipboard-backend = { workspace = true }\nrfd = \"0.15\"\n[dev-dependencies]\ndev-dialog = { workspace = true }\nnative_dialog = \"0.7\"\n[build-dependencies]\nbuild-clipboard = { workspace = true }\nclipboard_rs = \"0.2\"\n[target.'cfg(windows)'.dependencies]\ntarget-dialog = { workspace = true }\nplatform-clipboard = { package = \"arboard\", version = \"3\" }\n",
    )?;
    let mut violations = Vec::new();
    ManifestBoundaryRule::check_editor_manifest(&manifest, &mut violations)
        .map_err(|error| io::Error::other(error.to_string()))?;
    assert_eq!(violations.len(), 8);
    assert!(violations.iter().all(|v| v.rule == "editor-boundary"));
    Ok(())
}

#[test]
fn neutral_core_rejects_workspace_dependency_alias_and_host_allows_arboard() -> io::Result<()> {
    let fixture = Fixture::new()?;
    fixture.write(
        "Cargo.toml",
        "[workspace.dependencies]\nhost-clipboard = { package = \"arboard\", version = \"3\" }\n",
    )?;
    let manifest = fixture.write(
        "crates/katana-language-editor/Cargo.toml",
        "[dependencies]\nhost-clipboard = { workspace = true }\n",
    )?;
    let mut violations = Vec::new();
    ManifestBoundaryRule::check_editor_manifest(&manifest, &mut violations)
        .map_err(|error| io::Error::other(error.to_string()))?;
    assert_eq!(violations.len(), 1);

    let host = fixture.write(
        "tools/kle-storybook-host/Cargo.toml",
        "[dependencies]\narboard = \"3\"\n",
    )?;
    let mut host_violations = Vec::new();
    ManifestStorybookHostBoundary::check(&host, &mut host_violations)
        .map_err(|error| io::Error::other(error.to_string()))?;
    assert!(host_violations.is_empty());
    Ok(())
}
