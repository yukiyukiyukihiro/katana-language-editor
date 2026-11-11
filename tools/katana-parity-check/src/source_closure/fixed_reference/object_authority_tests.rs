use super::object_fixture::ObjectFixture;
use super::{
    FIXTURE_BYTES, FIXTURE_LIMIT, MODE_EXECUTABLE, MODE_NONSTANDARD, MODE_REGULAR, MODE_SUBMODULE,
    MODE_SYMLINK, MODE_TREE, PinnedGitSourceAuthority,
};

#[test]
fn sdk_written_fixture_authenticates_the_exact_pinned_blob() -> Result<(), String> {
    let fixture = ObjectFixture::new(b"independent fixture bytes".to_vec())?;
    let authority =
        PinnedGitSourceAuthority::for_test(fixture.root.path(), &fixture.pin, FIXTURE_LIMIT)?;
    let bytes = authority.read_path("Cargo.lock")?;
    drop(authority);
    drop(fixture);
    assert_eq!(bytes, b"independent fixture bytes");
    Ok(())
}

#[test]
fn fixture_limit_accepts_256_byte_blob_and_rejects_257_byte_blob() -> Result<(), String> {
    let accepted = ObjectFixture::new(vec![b'x'; FIXTURE_LIMIT])?;
    let accepted_authority =
        PinnedGitSourceAuthority::for_test(accepted.root.path(), &accepted.pin, FIXTURE_LIMIT)?;
    assert_eq!(
        accepted_authority.read_path("Cargo.lock")?.len(),
        FIXTURE_LIMIT
    );

    let rejected = ObjectFixture::new(vec![b'x'; FIXTURE_LIMIT + 1])?;
    let rejected_authority =
        PinnedGitSourceAuthority::for_test(rejected.root.path(), &rejected.pin, FIXTURE_LIMIT)?;
    assert!(rejected_authority.read_path("Cargo.lock").is_err());
    Ok(())
}

#[test]
fn missing_pinned_blob_is_rejected_without_a_fallback() -> Result<(), String> {
    let fixture = ObjectFixture::new(FIXTURE_BYTES.to_vec())?;
    std::fs::remove_file(fixture.loose_object_path(&fixture.blob_id))
        .map_err(|error| error.to_string())?;
    let authority =
        PinnedGitSourceAuthority::for_test(fixture.root.path(), &fixture.pin, FIXTURE_LIMIT)?;
    assert!(authority.read_path("Cargo.lock").is_err());
    Ok(())
}

#[test]
fn wrong_final_mode_and_duplicate_tree_names_are_rejected() -> Result<(), String> {
    let link = ObjectFixture::with_entries(FIXTURE_BYTES, &[MODE_SYMLINK])?;
    let authority = PinnedGitSourceAuthority::for_test(link.root.path(), &link.pin, FIXTURE_LIMIT)?;
    assert!(authority.read_path("Cargo.lock").is_err());

    let duplicate = ObjectFixture::with_entries(FIXTURE_BYTES, &[MODE_REGULAR, MODE_REGULAR])?;
    let authority =
        PinnedGitSourceAuthority::for_test(duplicate.root.path(), &duplicate.pin, FIXTURE_LIMIT)?;
    assert!(authority.read_path("Cargo.lock").is_err());

    for mode in [MODE_SUBMODULE, MODE_NONSTANDARD] {
        let invalid = ObjectFixture::with_entries(FIXTURE_BYTES, &[mode])?;
        let authority =
            PinnedGitSourceAuthority::for_test(invalid.root.path(), &invalid.pin, FIXTURE_LIMIT)?;
        assert!(authority.read_path("Cargo.lock").is_err());
    }
    Ok(())
}

#[test]
fn different_path_and_different_commit_pin_are_rejected() -> Result<(), String> {
    let fixture = ObjectFixture::new(FIXTURE_BYTES.to_vec())?;
    let authority =
        PinnedGitSourceAuthority::for_test(fixture.root.path(), &fixture.pin, FIXTURE_LIMIT)?;
    assert!(authority.read_path("other.lock").is_err());

    let other = ObjectFixture::new(b"independent other commit".to_vec())?;
    assert!(
        PinnedGitSourceAuthority::for_test(fixture.root.path(), &other.pin, FIXTURE_LIMIT,)
            .is_err()
    );
    Ok(())
}

#[test]
fn executable_blob_mode_is_accepted() -> Result<(), String> {
    let fixture = ObjectFixture::with_entries(b"executable", &[MODE_EXECUTABLE])?;
    let authority =
        PinnedGitSourceAuthority::for_test(fixture.root.path(), &fixture.pin, FIXTURE_LIMIT)?;
    assert_eq!(authority.read_path("Cargo.lock")?, b"executable");
    Ok(())
}

#[test]
fn intermediate_non_tree_modes_are_rejected() -> Result<(), String> {
    for mode in [MODE_TREE, MODE_REGULAR] {
        let fixture = ObjectFixture::with_entries(FIXTURE_BYTES, &[mode])?;
        let authority =
            PinnedGitSourceAuthority::for_test(fixture.root.path(), &fixture.pin, FIXTURE_LIMIT)?;
        assert!(authority.read_path("Cargo.lock/child").is_err());
    }
    Ok(())
}
