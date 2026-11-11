use super::super::manifest_storybook_host::ManifestStorybookHostBoundary;
use super::{Fixture, assert_rejected};
use std::io;

#[test]
fn accepts_only_unconditional_workspace_dev_egui() -> io::Result<()> {
    let fixture = Fixture::new()?;
    fixture.write(
        "Cargo.toml",
        "[workspace]\nmembers = [\"tools/kle-storybook-host\"]\n[workspace.dependencies]\negui = \"0.37\"\n",
    )?;
    let manifest = fixture.write(
        "tools/kle-storybook-host/Cargo.toml",
        "[dev-dependencies]\negui.workspace = true\n",
    )?;
    let mut violations = Vec::new();
    ManifestStorybookHostBoundary::check(&manifest, &mut violations)
        .map_err(|error| io::Error::other(error.to_string()))?;
    assert!(violations.is_empty());
    Ok(())
}

#[test]
fn rejects_egui_outside_the_workspace_dev_entry() -> io::Result<()> {
    let fixture = Fixture::new()?;
    let manifest = fixture.write(
        "tools/kle-storybook-host/Cargo.toml",
        "[dependencies]\negui = \"0.37\"\n[dev-dependencies]\negui = \"0.37\"\nversioned-egui = { package = \"egui\", version = \"0.37\" }\n[build-dependencies]\nbuild-egui = { package = \"egui\", version = \"0.37\" }\n[target.'cfg(unix)'.dependencies]\ntarget-egui = { package = \"egui\", version = \"0.37\" }\n[target.'cfg(windows)'.dev-dependencies]\negui = \"0.37\"\n",
    )?;
    assert_rejected(&manifest, 6)
}

#[test]
fn rejects_package_aliases_in_all_dependency_scopes() -> io::Result<()> {
    let fixture = Fixture::new()?;
    let manifest = fixture.write(
        "tools/kle-storybook-host/Cargo.toml",
        "[dependencies]\nlocal-ui = { package = \"egui\", version = \"0.36\" }\n[dev-dependencies]\nlocal-test-ui = { package = \"eframe\", version = \"0.36\" }\n[build-dependencies]\nfont-tools = { package = \"fontdue\", version = \"0.9\" }\n[target.'cfg(windows)'.dependencies]\nplatform-renderer = { package = \"resvg\", version = \"0.44\" }\n[target.'cfg(unix)'.dev-dependencies]\nplatform-font = { package = \"fontdb\", version = \"0.16\" }\n[target.'cfg(unix)'.build-dependencies]\nplatform-skia = { package = \"tiny-skia\", version = \"0.11\" }\n",
    )?;
    assert_rejected(&manifest, 6)
}

#[test]
fn rejects_workspace_ui_package_alias() -> io::Result<()> {
    let fixture = Fixture::new()?;
    fixture.write(
        "Cargo.toml",
        "[workspace]\nmembers = [\"tools/kle-storybook-host\"]\n[workspace.dependencies]\nlocal-ui = { package = \"egui\", version = \"0.36\" }\n",
    )?;
    let manifest = fixture.write(
        "tools/kle-storybook-host/Cargo.toml",
        "[dependencies]\nlocal-ui = { workspace = true }\n",
    )?;
    let mut violations = Vec::new();
    ManifestStorybookHostBoundary::check(&manifest, &mut violations)
        .map_err(|error| io::Error::other(error.to_string()))?;
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0].rule, "storybook-host-ui-dependency");
    Ok(())
}

#[test]
fn rejects_workspace_egui_in_production_build_target_and_alias_entries() -> io::Result<()> {
    let fixture = workspace_egui_fixture()?;
    for table in [
        "dependencies",
        "build-dependencies",
        "target.'cfg(unix)'.dependencies",
        "target.'cfg(unix)'.dev-dependencies",
        "target.'cfg(unix)'.build-dependencies",
    ] {
        let manifest = fixture.write(
            "tools/kle-storybook-host/Cargo.toml",
            &format!("[{table}]\negui.workspace = true\n"),
        )?;
        assert_rejected(&manifest, 1)?;
    }
    let manifest = fixture.write(
        "tools/kle-storybook-host/Cargo.toml",
        "[dev-dependencies]\naliased.workspace = true\n",
    )?;
    assert_rejected(&manifest, 1)
}

#[test]
fn rejects_dev_workspace_overrides_and_wrong_workspace_package() -> io::Result<()> {
    let fixture = workspace_egui_fixture()?;
    for entry in [
        "{ workspace = true, version = \"0.36\" }",
        "{ workspace = true, optional = true }",
        "{ workspace = true, package = \"egui\" }",
    ] {
        let manifest = fixture.write(
            "tools/kle-storybook-host/Cargo.toml",
            &format!("[dev-dependencies]\negui = {entry}\n"),
        )?;
        assert_rejected(&manifest, 1)?;
    }
    fixture.write("Cargo.toml",
        "[workspace]\n[workspace.dependencies]\negui = { package = \"eframe\", version = \"0.36\" }\n")?;
    let manifest = fixture.write(
        "tools/kle-storybook-host/Cargo.toml",
        "[dev-dependencies]\negui.workspace = true\n",
    )?;
    assert_rejected(&manifest, 1)
}

fn workspace_egui_fixture() -> io::Result<Fixture> {
    let fixture = Fixture::new()?;
    fixture.write("Cargo.toml", "[workspace]\n[workspace.dependencies]\negui = \"0.36\"\naliased = { package = \"egui\", version = \"0.36\" }\n")?;
    Ok(fixture)
}

#[test]
fn independent_storybook_host_rejects_package_aliases_in_all_dependency_scopes() -> io::Result<()> {
    rejects_package_aliases_in_all_dependency_scopes()
}

#[test]
fn independent_storybook_host_rejects_workspace_ui_package_alias() -> io::Result<()> {
    rejects_workspace_ui_package_alias()
}
