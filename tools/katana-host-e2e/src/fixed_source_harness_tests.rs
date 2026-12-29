use super::*;

#[test]
fn rejects_profile_with_wrong_revision() {
    let path = std::env::temp_dir().join(format!("kle-profile-{}", std::process::id()));
    assert!(std::fs::write(&path, r#"{"katana_revision":"wrong"}"#).is_ok());
    let result = FixedSourceHarnessBuilder::verify_profile(&path);
    assert!(matches!(
        result,
        Err(FixedSourceHarnessError::ProfileRevisionMismatch { .. })
    ));
    let _ = std::fs::remove_file(path);
}

#[test]
fn rejects_profile_without_revision() {
    let path = std::env::temp_dir().join(format!("kle-profile-missing-{}", std::process::id()));
    assert!(std::fs::write(&path, r#"{"profile_id":"macos-latest"}"#).is_ok());
    let result = FixedSourceHarnessBuilder::verify_profile(&path);
    assert!(matches!(
        result,
        Err(FixedSourceHarnessError::MissingProfileRevision { .. })
    ));
    assert!(std::fs::remove_file(path).is_ok());
}

#[test]
fn rejects_head_and_dirty_worktree() {
    let head = FixedSourceHarnessBuilder::validate_head("mutable-branch");
    assert!(matches!(
        head,
        Err(FixedSourceHarnessError::HeadMismatch { .. })
    ));
    let dirty = FixedSourceHarnessBuilder::validate_worktree(" M Cargo.toml");
    assert!(matches!(
        dirty,
        Err(FixedSourceHarnessError::DirtyWorktree { .. })
    ));
}

#[test]
fn generated_manifest_uses_fixed_absolute_sources() {
    let manifest = FixedSourceHarnessBuilder::manifest(
        Path::new("/readonly/katana"),
        Path::new("/readonly/kle"),
        Path::new("/readonly/kuc"),
    );
    assert!(manifest.contains("/readonly/katana/crates/katana-ui"));
    assert!(manifest.contains("/readonly/kle/tools/katana-host-e2e/src/lib.rs"));
    assert!(manifest.contains("fixed-host = ["));
    assert!(manifest.contains("optional = true"));
    assert!(!manifest.contains("katana-language-editor"));
    assert!(!manifest.contains("katana-ui-core"));
    assert!(!manifest.contains("/readonly/kuc"));
    assert!(!manifest.contains("../../../katana"));
}

#[test]
fn cargo_failure_is_typed_without_starting_a_process() {
    let error = FixedSourceHarnessError::CargoFailure {
        command: "cargo metadata",
        status: Some(101),
        stderr: "manifest failed".to_owned(),
    };
    assert!(matches!(
        error,
        FixedSourceHarnessError::CargoFailure {
            command: "cargo metadata",
            status: Some(101),
            ..
        }
    ));
}
