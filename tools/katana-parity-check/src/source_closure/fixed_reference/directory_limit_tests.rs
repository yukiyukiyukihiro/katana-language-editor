use super::directory_test_fixture::{DirectoryFixture, regular};

const MAX_ENTRIES: usize = 4096;
const MAX_KEY_BYTES: usize = 4096;
const MAX_KEYS_BYTES: usize = 8 * 1024 * 1024;
const READER_LIMIT: usize = 257;
const KEY_BYTES_PER_ENTRY: usize = 2048;

#[test]
fn entry_count_accepts_exact_limit_and_rejects_one_more() -> Result<(), String> {
    let fixture = DirectoryFixture::build(
        (0..MAX_ENTRIES)
            .map(|i| regular(format!("f{i:04}"), b"x"))
            .collect(),
    )?;
    assert_eq!(
        fixture.authority()?.directory_paths("data")?.len(),
        MAX_ENTRIES
    );
    let fixture = DirectoryFixture::build(
        (0..=MAX_ENTRIES)
            .map(|i| regular(format!("f{i:04}"), b"x"))
            .collect(),
    )?;
    assert!(fixture.authority()?.directory_paths("data").is_err());
    Ok(())
}

#[test]
fn utf8_key_byte_limit_accepts_exact_limit_and_rejects_one_more() -> Result<(), String> {
    let marker = "日本語⭐️";
    let name_bytes = MAX_KEY_BYTES - "data/".len();
    let exact = format!(
        "{}{}",
        marker.repeat(name_bytes / marker.len()),
        "k".repeat(name_bytes % marker.len())
    );
    let fixture = DirectoryFixture::build(vec![regular(exact.as_bytes(), b"x")])?;
    assert_eq!(
        fixture.authority()?.directory_paths("data")?[0].len(),
        MAX_KEY_BYTES
    );
    let over = format!("{exact}k");
    let fixture = DirectoryFixture::build(vec![regular(over, b"x")])?;
    assert!(fixture.authority()?.directory_paths("data").is_err());
    Ok(())
}

#[test]
fn aggregate_key_bytes_accept_exact_limit_and_reject_one_more() -> Result<(), String> {
    let exact = aggregate_entries(false);
    let fixture = DirectoryFixture::build(exact)?;
    let paths = fixture.authority()?.directory_paths("data")?;
    assert_eq!(paths.iter().map(String::len).sum::<usize>(), MAX_KEYS_BYTES);

    let over = aggregate_entries(true);
    let fixture = DirectoryFixture::build(over)?;
    assert!(fixture.authority()?.directory_paths("data").is_err());
    Ok(())
}

fn aggregate_entries(add_one: bool) -> Vec<super::directory_test_fixture::Entry> {
    (0..MAX_ENTRIES)
        .map(|index| {
            let prefix = format!("n{index:04}");
            let key_bytes = KEY_BYTES_PER_ENTRY + usize::from(add_one && index == 0);
            let name = format!(
                "{prefix}{}",
                "x".repeat(key_bytes - "data/".len() - prefix.len())
            );
            regular(name, b"shared SDK blob")
        })
        .collect()
}

#[test]
fn oversized_names_are_rejected_before_component_collection() -> Result<(), String> {
    let fixture = DirectoryFixture::build(vec![regular("a/".repeat(MAX_KEY_BYTES), b"x")])?;
    let error = fixture
        .authority()?
        .directory_paths("data")
        .err()
        .ok_or("oversized slash-containing name was accepted")?;
    assert!(error.contains("key exceeds the byte limit"), "{error}");
    let error = fixture
        .authority()?
        .directory_paths(&"a/".repeat(MAX_KEY_BYTES))
        .err()
        .ok_or("oversized directory path was accepted")?;
    assert!(error.contains("path exceeds the key byte limit"), "{error}");
    Ok(())
}

#[test]
fn per_object_limit_is_checked_for_non_json_blobs_too() -> Result<(), String> {
    let fixture = DirectoryFixture::build(vec![regular(b"binary.dat", &[b'x'; READER_LIMIT])])?;
    let authority =
        super::PinnedGitSourceAuthority::for_test(fixture.root.path(), &fixture.pin, READER_LIMIT)?;
    assert!(authority.directory_paths("data").is_ok());

    let fixture = DirectoryFixture::build(vec![regular(b"binary.dat", &[b'x'; READER_LIMIT + 1])])?;
    let authority =
        super::PinnedGitSourceAuthority::for_test(fixture.root.path(), &fixture.pin, READER_LIMIT)?;
    assert!(authority.directory_paths("data").is_err());
    Ok(())
}
