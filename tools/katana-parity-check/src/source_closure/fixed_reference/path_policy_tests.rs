use super::super::PinnedGitSourceAuthority;
use super::{CHECKOUT_LIMIT, FIXTURE_BYTES, OVER_LIMIT};
use crate::capability_manifest::capability_manifest_test_fixtures::FixtureBuilder;
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::symlink;

#[test]
fn checkout_comparison_rejects_mismatch_and_reads_only_limit_plus_one() -> Result<(), String> {
    let fixture = FixtureBuilder::root()?;
    fs::write(fixture.path().join("Cargo.lock"), FIXTURE_BYTES)
        .map_err(|error| error.to_string())?;
    PinnedGitSourceAuthority::checkout_matches(
        fixture.path(),
        "Cargo.lock",
        FIXTURE_BYTES,
        CHECKOUT_LIMIT,
    )?;
    assert!(
        PinnedGitSourceAuthority::checkout_matches(
            fixture.path(),
            "Cargo.lock",
            b"different",
            CHECKOUT_LIMIT
        )
        .is_err()
    );
    assert!(
        PinnedGitSourceAuthority::checkout_matches(
            fixture.path(),
            "Cargo.lock",
            FIXTURE_BYTES,
            OVER_LIMIT
        )
        .is_err()
    );
    Ok(())
}

#[test]
#[cfg(unix)]
fn checkout_comparison_rejects_symlink_and_dangling_checkout_input() -> Result<(), String> {
    let fixture = FixtureBuilder::root()?;
    let outside = fixture.path().join("outside");
    fs::write(&outside, FIXTURE_BYTES).map_err(|error| error.to_string())?;
    symlink(&outside, fixture.path().join("Cargo.lock")).map_err(|error| error.to_string())?;
    assert_checkout_symlink_inputs_rejected(fixture.path())?;
    Ok(())
}

#[cfg(unix)]
fn assert_checkout_symlink_inputs_rejected(root: &std::path::Path) -> Result<(), String> {
    assert!(
        PinnedGitSourceAuthority::checkout_matches(
            root,
            "Cargo.lock",
            FIXTURE_BYTES,
            super::MAX_OBJECT_BYTES
        )
        .is_err()
    );
    assert!(
        PinnedGitSourceAuthority::checkout_matches(
            root,
            "missing",
            FIXTURE_BYTES,
            super::MAX_OBJECT_BYTES
        )
        .is_err()
    );
    symlink("absent-target", root.join("dangling")).map_err(|error| error.to_string())?;
    assert!(
        PinnedGitSourceAuthority::checkout_matches(
            root,
            "dangling",
            FIXTURE_BYTES,
            super::MAX_OBJECT_BYTES
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn source_path_parser_rejects_platform_and_traversal_forms() -> Result<(), String> {
    for path in [
        "",
        "/etc/passwd",
        "a//b",
        "a/../b",
        "a/./b",
        "a\\b",
        "C:/a",
        "a\n",
    ] {
        assert!(
            PinnedGitSourceAuthority::checked_components(path).is_err(),
            "accepted {path:?}"
        );
    }
    assert_eq!(
        PinnedGitSourceAuthority::checked_components("src/lib.rs")?,
        ["src", "lib.rs"]
    );
    Ok(())
}

#[test]
#[cfg(unix)]
fn dangling_alternates_symlink_is_not_treated_as_absent() -> Result<(), String> {
    let fixture = FixtureBuilder::root()?;
    let git_dir = fixture.path().join(".git");
    let alternates_dir = git_dir.join("objects/info");
    fs::create_dir_all(&alternates_dir).map_err(|error| error.to_string())?;
    symlink("missing-alternate", alternates_dir.join("alternates"))
        .map_err(|error| error.to_string())?;
    assert!(PinnedGitSourceAuthority::reject_control_files(&git_dir).is_err());
    Ok(())
}

#[test]
#[cfg(unix)]
fn intermediate_git_directories_reject_symlinks_and_dangling_paths() -> Result<(), String> {
    for relative in ["info", "objects/info", "objects/pack"] {
        for dangling in [false, true] {
            let fixture = FixtureBuilder::root()?;
            let git_dir = fixture.path().join(".git");
            let target = fixture.path().join("outside");
            if !dangling {
                fs::create_dir_all(&target).map_err(|error| error.to_string())?;
            }
            let path = git_dir.join(relative);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(|error| error.to_string())?;
            }
            symlink(&target, &path).map_err(|error| error.to_string())?;
            assert!(PinnedGitSourceAuthority::reject_control_files(&git_dir).is_err());
        }
    }
    Ok(())
}
