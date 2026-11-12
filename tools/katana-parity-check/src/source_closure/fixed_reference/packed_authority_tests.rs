use super::PinnedGitSourceAuthority;
use super::packed_fixture::{
    BASE_BLOB, BASE_SIZE, COMMIT, EDITED_BLOB, EDITED_SIZE, PackedFixture,
};
use gix_odb::HeaderExt;

const FIXTURE_LIMIT: usize = 64 * 1024;
const PACKED_WORKING_LIMIT: usize = 256;
const EXPECTED_EDITED_BODY: &str = "# Owned Cargo.lock fixture\n# 日本語の固定本文です。表示差分の基準行です。\n# 正確な異体字セレクタ付き文字: ⭐️\n[metadata]\nversion = 1\nchecksum = \"fixture-edited\"\n";

fn object_id(hex: &str) -> Result<gix_hash::ObjectId, String> {
    gix_hash::ObjectId::from_hex(hex.as_bytes()).map_err(|error| error.to_string())
}

#[test]
fn actual_packed_commit_reads_independently_authored_blob_and_observes_delta() -> Result<(), String>
{
    let fixture = PackedFixture::new()?;
    let reader = PinnedGitSourceAuthority::for_test(fixture.root.path(), COMMIT, FIXTURE_LIMIT)?;
    let body = reader.read_path("Cargo.lock")?;
    let base = reader
        .odb
        .header(object_id(BASE_BLOB)?)
        .map_err(|error| format!("base blob header: {error}"))?;
    let edited = reader
        .odb
        .header(object_id(EDITED_BLOB)?)
        .map_err(|error| format!("edited blob header: {error}"))?;
    assert_eq!(base.kind(), gix_object::Kind::Blob);
    assert_eq!(base.size(), BASE_SIZE);
    assert_eq!(edited.kind(), gix_object::Kind::Blob);
    assert_eq!(edited.size(), EDITED_SIZE);
    let delta_counts = [
        base.num_deltas()
            .ok_or_else(|| "base blob was not read from a pack".to_owned())?,
        edited
            .num_deltas()
            .ok_or_else(|| "edited blob was not read from a pack".to_owned())?,
    ];
    assert!(delta_counts.iter().any(|count| *count > 0));

    drop(reader);
    drop(fixture);
    assert_eq!(body, EXPECTED_EDITED_BODY.as_bytes());
    assert_eq!(body.len(), EDITED_SIZE as usize);
    Ok(())
}

#[test]
fn packed_delta_workspace_limit_rejects_object_during_find() -> Result<(), String> {
    let fixture = PackedFixture::new()?;
    let normal = PinnedGitSourceAuthority::for_test(fixture.root.path(), COMMIT, FIXTURE_LIMIT)?;
    let small =
        PinnedGitSourceAuthority::for_test(fixture.root.path(), COMMIT, PACKED_WORKING_LIMIT)?;
    let mut delta_blob = None;

    for hex in [BASE_BLOB, EDITED_BLOB] {
        let oid = object_id(hex)?;
        let header = small
            .odb
            .header(oid)
            .map_err(|error| format!("packed blob header: {error}"))?;
        assert_eq!(header.kind(), gix_object::Kind::Blob);
        let delta_count = header
            .num_deltas()
            .ok_or_else(|| format!("blob {hex} was not read from a pack"))?;
        if delta_count > 0 {
            delta_blob = Some((oid, header.size()));
        }
    }

    let (oid, size) =
        delta_blob.ok_or_else(|| "fixture has no delta-compressed blob".to_owned())?;
    assert_packed_delta_limit(&normal, &small, oid, size)?;
    Ok(())
}

fn assert_packed_delta_limit(
    normal: &PinnedGitSourceAuthority,
    small: &PinnedGitSourceAuthority,
    oid: gix_hash::ObjectId,
    size: u64,
) -> Result<(), String> {
    assert!(size <= PACKED_WORKING_LIMIT as u64);
    let bytes = normal.object_bytes(&oid, gix_object::Kind::Blob)?;
    assert_eq!(bytes.len() as u64, size);
    let error = small
        .object_bytes(&oid, gix_object::Kind::Blob)
        .err()
        .ok_or_else(|| "small allocation limit did not reject the packed delta".to_owned())?;
    assert!(error.starts_with("read Git object:"), "{error}");
    Ok(())
}

#[test]
fn empty_truncated_pack_is_rejected() -> Result<(), String> {
    let fixture = PackedFixture::empty_pack()?;
    let result = PinnedGitSourceAuthority::for_test(fixture.root.path(), COMMIT, FIXTURE_LIMIT)
        .and_then(|reader| reader.read_path("Cargo.lock"));
    assert!(result.is_err());
    Ok(())
}
