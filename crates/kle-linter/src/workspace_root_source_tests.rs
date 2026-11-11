use super::Fixture;
use crate::{KleLinter, Violation, workspace::WorkspaceModel};
use std::io;

#[test]
fn detects_flat_and_nested_root_sources() -> io::Result<()> {
    let fixture = Fixture::new()?;
    fixture.write("src/root.rs", "fn root() {}")?;
    fixture.write("src/nested/module.rs", "fn nested() {}")?;
    let workspace =
        WorkspaceModel::load(&fixture.root).map_err(|error| io::Error::other(error.to_string()))?;
    assert_eq!(workspace.rust_files().len(), 2);
    let findings = findings(&fixture)?;
    assert_rejected(&fixture, &findings, "src/root.rs");
    assert_rejected(&fixture, &findings, "src/nested/module.rs");
    Ok(())
}

#[test]
fn detects_ignored_and_hidden_root_sources() -> io::Result<()> {
    let fixture = Fixture::new()?;
    fixture.write(".git/HEAD", "ref: refs/heads/master\n")?;
    fixture.write(".gitignore", "ignored.rs\n")?;
    fixture.write("src/ignored.rs", "fn ignored() {}")?;
    fixture.write("src/.hidden.rs", "fn hidden() {}")?;
    let workspace =
        WorkspaceModel::load(&fixture.root).map_err(|error| io::Error::other(error.to_string()))?;
    assert_eq!(workspace.rust_files().len(), 2);
    let findings = findings(&fixture)?;
    assert_rejected(&fixture, &findings, "src/ignored.rs");
    assert_rejected(&fixture, &findings, "src/.hidden.rs");
    Ok(())
}

#[test]
fn rejects_root_sources_but_not_package_sources() -> io::Result<()> {
    let fixture = Fixture::new()?;
    fixture.write("src/root.rs", "fn root() {}")?;
    fixture.write(
        "crates/katana-language-editor/src/package.rs",
        "fn package() {}",
    )?;
    let violations = findings(&fixture)?;
    let root_source = fixture.root.join("src/root.rs");
    let package_source = fixture
        .root
        .join("crates/katana-language-editor/src/package.rs");
    assert!(violations.iter().any(|violation| {
        violation.rule == "source-outside-package" && violation.file == root_source
    }));
    assert!(!violations.iter().any(|violation| {
        violation.rule == "source-outside-package" && violation.file == package_source
    }));
    Ok(())
}

fn findings(fixture: &Fixture) -> io::Result<Vec<Violation>> {
    fixture.write_architecture_manifests()?;
    KleLinter::lint_workspace(&fixture.root).map_err(|error| io::Error::other(error.to_string()))
}

fn assert_rejected(fixture: &Fixture, findings: &[Violation], relative: &str) {
    let expected = fixture.root.join(relative);
    assert!(
        findings.iter().any(|finding| {
            finding.rule == "source-outside-package" && finding.file == expected
        }),
        "missing placement finding for {expected:?}"
    );
}
