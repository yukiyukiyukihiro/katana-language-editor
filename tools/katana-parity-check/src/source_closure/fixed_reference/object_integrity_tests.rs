use super::PinnedGitSourceAuthority;
use super::object_fixture::ObjectFixture;

const FIXTURE_LIMIT: usize = 256;
const MODE_REGULAR: u32 = 0o100644;

#[test]
fn altered_blob_is_rejected_by_its_expected_oid() -> Result<(), String> {
    let fixture = ObjectFixture::new(b"expected".to_vec())?;
    fixture.overwrite_object(gix_object::Kind::Blob, &fixture.blob_id, b"changed")?;
    let reader =
        PinnedGitSourceAuthority::for_test(fixture.root.path(), &fixture.pin, FIXTURE_LIMIT)?;
    let error = reader
        .read_path("Cargo.lock")
        .err()
        .ok_or_else(|| "altered blob was accepted".to_owned())?;
    assert!(
        error.starts_with("Git object checksum:"),
        "unexpected altered-blob error: {error}"
    );
    Ok(())
}

#[test]
fn altered_tree_is_rejected_before_path_resolution() -> Result<(), String> {
    let fixture = ObjectFixture::new(b"expected".to_vec())?;
    let blob = gix_hash::ObjectId::from_hex(fixture.blob_id.as_bytes())
        .map_err(|error| error.to_string())?;
    let mode = gix_object::tree::EntryMode::try_from(MODE_REGULAR)
        .map_err(|error| format!("invalid tree mode: {error}"))?;
    let tree = gix_object::Tree {
        entries: vec![gix_object::tree::Entry {
            mode,
            filename: b"different".to_vec().into(),
            oid: blob,
        }],
    };
    fixture.overwrite_with_object(fixture.tree_id(), &tree)?;
    let reader =
        PinnedGitSourceAuthority::for_test(fixture.root.path(), &fixture.pin, FIXTURE_LIMIT)?;
    let error = reader
        .read_path("Cargo.lock")
        .err()
        .ok_or_else(|| "altered tree was accepted".to_owned())?;
    assert!(
        error.starts_with("Git object checksum:"),
        "unexpected altered-tree error: {error}"
    );
    Ok(())
}

#[test]
fn altered_commit_is_rejected_before_its_tree_is_trusted() -> Result<(), String> {
    let fixture = ObjectFixture::new(b"expected".to_vec())?;
    let tree = gix_hash::ObjectId::from_hex(fixture.tree_id().as_bytes())
        .map_err(|error| error.to_string())?;
    let commit = gix_object::Commit {
        tree,
        parents: Default::default(),
        author: Default::default(),
        committer: Default::default(),
        encoding: None,
        message: b"changed".to_vec().into(),
        extra_headers: Vec::new(),
    };
    fixture.overwrite_with_object(&fixture.pin, &commit)?;
    let error =
        PinnedGitSourceAuthority::for_test(fixture.root.path(), &fixture.pin, FIXTURE_LIMIT)
            .err()
            .ok_or_else(|| "altered commit was accepted".to_owned())?;
    assert!(
        error.starts_with("Git object checksum:"),
        "unexpected altered-commit error: {error}"
    );
    Ok(())
}

#[test]
fn trailing_malformed_tree_bytes_are_rejected_by_full_decode() -> Result<(), String> {
    let fixture = ObjectFixture::with_trailing_tree_byte(b"expected")?;
    let reader =
        PinnedGitSourceAuthority::for_test(fixture.root.path(), &fixture.pin, FIXTURE_LIMIT)?;
    assert!(reader.read_path("Cargo.lock").is_err());
    Ok(())
}
