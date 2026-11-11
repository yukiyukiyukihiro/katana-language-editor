use std::fs;
use std::path::{Path, PathBuf};

use super::{ProbeResult, SourcePathIdentity};
use crate::capability_manifest::capability_manifest_test_fixtures::FixtureBuilder;

fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    fs::write(path, bytes).map_err(|error| error.to_string())
}

#[test]
fn identity_preserves_logical_path_and_accepts_unicode_crlf_bytes() -> Result<(), String> {
    let fixture = FixtureBuilder::root()?;
    let path = fixture.path().join("src/日本語.rs");
    write(&path, "fn source() {}\r\n".as_bytes())?;

    let identity = SourcePathIdentity::new(fixture.path(), &path)?;

    let expected_root = fixture
        .path()
        .canonicalize()
        .map_err(|error| error.to_string())?;
    assert_eq!(identity.path(), expected_root.join("src/日本語.rs"));
    assert_eq!(
        identity
            .path()
            .strip_prefix(&expected_root)
            .map_err(|error| error.to_string())?,
        Path::new("src/日本語.rs")
    );
    assert_eq!(
        fs::read(identity.path()).map_err(|error| error.to_string())?,
        "fn source() {}\r\n".as_bytes()
    );
    Ok(())
}

#[test]
fn identity_rejects_missing_foreign_directory_and_non_normal_paths() -> Result<(), String> {
    let fixture = FixtureBuilder::root()?;
    let file = fixture.path().join("src/file.rs");
    write(&file, b"source")?;
    let foreign = fixture.path().join("../foreign.rs");
    let directory = fixture.path().join("src/dir");
    fs::create_dir_all(&directory).map_err(|error| error.to_string())?;

    assert!(
        SourcePathIdentity::new(fixture.path(), &fixture.path().join("src/missing.rs")).is_err()
    );
    assert!(SourcePathIdentity::new(fixture.path(), &foreign).is_err());
    assert!(SourcePathIdentity::new(fixture.path(), &directory).is_err());
    assert!(
        SourcePathIdentity::new(fixture.path(), &fixture.path().join("src/../src/file.rs"))
            .is_err()
    );
    assert!(SourcePathIdentity::new(fixture.path(), Path::new("src/file.rs")).is_err());
    Ok(())
}

#[test]
fn missing_prefix_does_not_hide_rejected_path_components() -> Result<(), String> {
    let fixture = FixtureBuilder::root()?;
    let ordinary_missing = fixture.path().join("missing/source.rs");
    let invalid_suffix = fixture.path().join("missing/../source.rs");
    assert!(matches!(
        SourcePathIdentity::probe(fixture.path(), &ordinary_missing),
        ProbeResult::Missing
    ));
    assert!(matches!(
        SourcePathIdentity::probe(fixture.path(), &invalid_suffix),
        ProbeResult::Rejected(_)
    ));
    Ok(())
}

#[cfg(unix)]
#[test]
fn identity_rejects_symlink_components_and_terminal_substitution() -> Result<(), String> {
    use std::os::unix::fs::symlink;

    let fixture = FixtureBuilder::root()?;
    let captured = fixture.path().join("src/b.rs");
    write(&captured, b"captured")?;
    let terminal = fixture.path().join("src/a.rs");
    symlink(&captured, &terminal).map_err(|error| error.to_string())?;
    let nested_target = fixture.path().join("src/nested/target.rs");
    write(&nested_target, b"nested")?;
    let intermediate = fixture.path().join("src/alias");
    symlink("nested", &intermediate).map_err(|error| error.to_string())?;

    assert!(SourcePathIdentity::new(fixture.path(), &terminal).is_err());
    assert!(SourcePathIdentity::new(fixture.path(), &intermediate.join("target.rs")).is_err());
    Ok(())
}

#[cfg(unix)]
#[test]
fn identity_rejects_non_utf8_path_components() -> Result<(), String> {
    use std::os::unix::ffi::OsStringExt;

    let fixture = FixtureBuilder::root()?;
    let mut name = PathBuf::from("src");
    name.push(std::ffi::OsString::from_vec(vec![
        0x66, 0x80, 0x2e, 0x72, 0x73,
    ]));
    let path = fixture.path().join(name);
    let ProbeResult::Rejected(reason) = SourcePathIdentity::probe(fixture.path(), &path) else {
        return Err("non-UTF-8 path was not rejected before filesystem access".into());
    };
    assert!(reason.contains("not normalized UTF-8"), "{reason}");
    Ok(())
}
