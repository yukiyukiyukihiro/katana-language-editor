use super::directory_test_fixture::{DirectoryFixture, entry, regular};
use super::{
    MODE_EXECUTABLE, MODE_NONSTANDARD, MODE_REGULAR, MODE_SUBMODULE, MODE_SYMLINK, MODE_TREE,
};

const NON_UTF8_BYTE: u8 = 0xff;

#[test]
fn directory_returns_sorted_keys_and_authenticates_every_blob() -> Result<(), String> {
    let fixture =
        DirectoryFixture::build(vec![regular(b"z.json", b"z"), regular(b"a.json", b"a")])?;
    assert_eq!(
        fixture.authority()?.directory_paths("data")?,
        ["data/a.json", "data/z.json"]
    );
    Ok(())
}

#[test]
fn regular_and_executable_modes_are_accepted() -> Result<(), String> {
    let fixture = DirectoryFixture::build(vec![
        entry(b"script", MODE_EXECUTABLE, b"not json"),
        entry(b"plain", MODE_REGULAR, b"also not json"),
    ])?;
    assert_eq!(fixture.authority()?.directory_paths("data")?.len(), 2);
    Ok(())
}

#[test]
fn malformed_names_and_duplicate_names_are_rejected() -> Result<(), String> {
    for name in [b"bad/name".as_slice(), b"bad:name", b"bad\\name", b".."] {
        let fixture = DirectoryFixture::build(vec![regular(name, b"x")])?;
        assert!(
            fixture.authority()?.directory_paths("data").is_err(),
            "{name:?}"
        );
    }
    let fixture = DirectoryFixture::build(vec![regular(b"same", b"1"), regular(b"same", b"2")])?;
    assert!(fixture.authority()?.directory_paths("data").is_err());
    let fixture = DirectoryFixture::build(vec![regular(vec![NON_UTF8_BYTE], b"x")])?;
    assert!(fixture.authority()?.directory_paths("data").is_err());
    for name in [b"line\nfeed".as_slice(), b"tab\tname"] {
        let fixture = DirectoryFixture::build(vec![regular(name, b"x")])?;
        assert!(
            fixture.authority()?.directory_paths("data").is_err(),
            "{name:?}"
        );
    }
    let malformed = DirectoryFixture::build_with_null_name()?;
    assert!(malformed.authority()?.directory_paths("data").is_err());
    Ok(())
}

#[test]
fn unsupported_modes_missing_blobs_and_invalid_object_checksums_are_rejected() -> Result<(), String>
{
    let bad_tree = DirectoryFixture::build_with_trailing_tree_byte(vec![regular(b"entry", b"x")])?;
    assert!(bad_tree.authority()?.directory_paths("data").is_err());
    for mode in [MODE_SYMLINK, MODE_SUBMODULE, MODE_TREE, MODE_NONSTANDARD] {
        let fixture = DirectoryFixture::build(vec![entry(b"entry", mode, b"x")])?;
        assert!(fixture.authority()?.directory_paths("data").is_err());
    }
    let missing = DirectoryFixture::build(vec![regular(b"missing", b"x")])?;
    std::fs::remove_file(missing.blob_path(0)).map_err(|error| error.to_string())?;
    assert!(missing.authority()?.directory_paths("data").is_err());

    let corrupt = DirectoryFixture::build(vec![
        regular(b"original", b"original payload"),
        regular(b"replacement", b"different SDK payload"),
    ])?;
    std::fs::remove_file(corrupt.blob_path(0)).map_err(|error| error.to_string())?;
    std::fs::copy(corrupt.blob_path(1), corrupt.blob_path(0)).map_err(|error| error.to_string())?;
    assert!(corrupt.authority()?.directory_paths("data").is_err());
    Ok(())
}

#[test]
fn fixed_locale_directory_has_eleven_entries_and_metadata_in_read_only_root() -> Result<(), String>
{
    let root = crate::source_closure::fixed_reference::fixed_reference_root()?;
    let paths = super::PinnedGitSourceAuthority::production(root)?
        .directory_paths("crates/katana-ui/locales")?;
    assert_eq!(paths.len(), 11);
    assert!(
        paths
            .iter()
            .any(|path| path == "crates/katana-ui/locales/languages.json")
    );
    assert!(
        std::fs::metadata(root)
            .map_err(|error| error.to_string())?
            .permissions()
            .readonly()
    );
    Ok(())
}

#[test]
fn recursive_directory_rejects_a_blob_in_place_of_a_tree() -> Result<(), String> {
    let fixture = DirectoryFixture::build(vec![entry(b"nested", MODE_TREE, b"not a tree")])?;
    assert!(fixture.authority()?.directory_tree_paths("data").is_err());
    Ok(())
}
