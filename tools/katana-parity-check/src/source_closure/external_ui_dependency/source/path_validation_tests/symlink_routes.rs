use std::fs;
use std::path::Path;

use super::dependency_sources;
use super::{assert_rejected, hash, lock, valid_source, write_manifest};
use crate::capability_manifest::capability_manifest_test_fixtures::FixtureBuilder;

#[cfg(unix)]
#[test]
fn source_and_checksum_symlinks_are_unresolved() -> Result<(), String> {
    let fixture = FixtureBuilder::root()?;
    let outside = FixtureBuilder::root()?;
    rejects_direct_source_symlink(fixture.path(), outside.path())?;
    rejects_ancestor_symlink(fixture.path(), outside.path())?;
    rejects_checksum_symlink(fixture.path(), outside.path())?;
    Ok(())
}

#[cfg(unix)]
fn rejects_direct_source_symlink(fixture: &Path, outside: &Path) -> Result<(), String> {
    use std::os::unix::fs::symlink;
    fs::create_dir(fixture.join("src")).map_err(|error| error.to_string())?;
    fs::write(outside.join("foreign.rs"), valid_source()).map_err(|error| error.to_string())?;
    symlink(outside.join("foreign.rs"), fixture.join("src/file.rs"))
        .map_err(|error| error.to_string())?;
    write_manifest(
        fixture,
        "lock-checksum",
        &[("src/file.rs", &hash(valid_source().as_bytes()))],
    )?;
    let (_, symbols, _, _, unresolved) = dependency_sources(
        fixture,
        &fixture.join("missing.crate"),
        &lock("lock-checksum".into()),
    );
    assert!(symbols.is_empty());
    assert_rejected(&unresolved, "contains a symlink");
    Ok(())
}

#[cfg(unix)]
fn rejects_ancestor_symlink(fixture: &Path, outside: &Path) -> Result<(), String> {
    use std::os::unix::fs::symlink;
    symlink(outside, fixture.join("ancestor")).map_err(|error| error.to_string())?;
    write_manifest(
        fixture,
        "lock-checksum",
        &[("ancestor/foreign.rs", &hash(valid_source().as_bytes()))],
    )?;
    let (files, symbols, spans, _, unresolved) = dependency_sources(
        fixture,
        &fixture.join("missing.crate"),
        &lock("lock-checksum".into()),
    );
    assert!(files.is_empty() && symbols.is_empty() && spans.is_empty());
    assert_rejected(&unresolved, "contains a symlink");
    Ok(())
}

#[cfg(unix)]
fn rejects_checksum_symlink(fixture: &Path, outside: &Path) -> Result<(), String> {
    use std::os::unix::fs::symlink;
    write_manifest(outside, "lock-checksum", &[])?;
    fs::remove_file(fixture.join(".cargo-checksum.json")).map_err(|error| error.to_string())?;
    symlink(
        outside.join(".cargo-checksum.json"),
        fixture.join(".cargo-checksum.json"),
    )
    .map_err(|error| error.to_string())?;
    let (_, symbols, _, _, unresolved) = dependency_sources(
        fixture,
        &fixture.join("missing.crate"),
        &lock("lock-checksum".into()),
    );
    assert!(symbols.is_empty());
    assert_rejected(&unresolved, "checksum manifest contains a symlink");
    Ok(())
}
