use flate2::{Compression, write::GzEncoder};
use std::fs;
use std::io::Cursor;
use tar::{Builder, EntryType, Header};

use super::super::super::super::super::capability_manifest::capability_manifest_test_fixtures::FixtureBuilder;
use super::super::archive::rust_file_hashes;
use super::super::archive_tests::{lock, manifest};

#[test]
fn links_and_compressed_limit_are_rejected() -> Result<(), String> {
    let fixture = FixtureBuilder::root()?;
    let path = fixture.path().join("egui-0.36.1.crate");
    let mut tar = Builder::new(GzEncoder::new(Vec::new(), Compression::default()));
    let mut header = Header::new_gnu();
    header.set_entry_type(EntryType::Symlink);
    header.set_size(0);
    header
        .set_link_name("outside")
        .map_err(|error| error.to_string())?;
    header.set_cksum();
    tar.append_data(&mut header, "egui-0.36.1/src/lib.rs", Cursor::new([]))
        .map_err(|error| error.to_string())?;
    let bytes = tar
        .into_inner()
        .map_err(|error| error.to_string())?
        .finish()
        .map_err(|error| error.to_string())?;
    fs::write(&path, &bytes).map_err(|error| error.to_string())?;
    assert!(rust_file_hashes(&path, &lock(&bytes), &manifest(&["src/lib.rs"])).is_err());
    let oversized = fixture.path().join("oversized.crate");
    fs::File::create(&oversized)
        .map_err(|error| error.to_string())?
        .set_len(64 * 1024 * 1024 + 1)
        .map_err(|error| error.to_string())?;
    let error = rust_file_hashes(&oversized, &lock(b"x"), &manifest(&[]))
        .err()
        .ok_or_else(|| "oversized archive unexpectedly passed validation".to_owned())?;
    assert!(error.contains("64MiB"));
    Ok(())
}
