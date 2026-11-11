use std::fs;
use std::io::Cursor;

use flate2::{Compression, write::GzEncoder};
use tar::{Builder, Header};

use super::super::super::super::capability_manifest::capability_manifest_test_fixtures::FixtureBuilder;
use super::super::super::fingerprint::sha256_hex;
use super::super::lock::LockPackage;
use super::{captured_dependency_sources, dependency_sources};

const ENTRIES: &str = "struct TextEdit; impl TextEdit { fn multiline() {} fn load_state() {} fn store_state() {} fn show() {} } enum Event { Paste } struct InputState; impl InputState { fn consume_shortcut() {} }";
const MODE: u32 = 0o644;

fn archive(
    root: &std::path::Path,
    entries: &[(&str, &[u8])],
) -> Result<(std::path::PathBuf, String), String> {
    let mut tar = Builder::new(GzEncoder::new(Vec::new(), Compression::default()));
    for (path, bytes) in entries {
        let mut header = Header::new_gnu();
        header.set_size(bytes.len() as u64);
        header.set_mode(MODE);
        header.set_cksum();
        tar.append_data(
            &mut header,
            format!("egui-0.36.1/{path}"),
            Cursor::new(*bytes),
        )
        .map_err(|error| error.to_string())?;
    }
    let bytes = tar
        .into_inner()
        .map_err(|error| error.to_string())?
        .finish()
        .map_err(|error| error.to_string())?;
    let path = root.join("egui-0.36.1.crate");
    fs::write(&path, &bytes).map_err(|error| error.to_string())?;
    Ok((
        path,
        sha256_hex(&bytes).trim_start_matches("sha256:").into(),
    ))
}

#[test]
fn authenticated_archive_keeps_entryless_source_hash() -> Result<(), String> {
    let fixture = FixtureBuilder::root()?;
    let entryless = "pub struct 日本語;\r\n".as_bytes();
    let entries = [
        ("src/entries.rs", ENTRIES.as_bytes()),
        ("src/entryless.rs", entryless),
    ];
    fs::create_dir(fixture.path().join("src")).map_err(|error| error.to_string())?;
    for (path, bytes) in entries {
        fs::write(fixture.path().join(path), bytes).map_err(|error| error.to_string())?;
    }
    let (archive_path, checksum) = archive(fixture.path(), &entries)?;
    let lock = LockPackage {
        version: "0.36.1".into(),
        checksum,
        ..LockPackage::default()
    };
    let (files, symbols, spans, _, unresolved) =
        dependency_sources(fixture.path(), &archive_path, &lock);
    assert!(unresolved.is_empty(), "{unresolved:?}");
    assert_eq!(symbols.len(), 6);
    assert_eq!(spans.len(), 6);
    assert_eq!(files.len(), 2);
    assert_eq!(files[0].path, "egui/src/entries.rs");
    assert_eq!(files[1].path, "egui/src/entryless.rs");
    assert_eq!(files[1].sha256, sha256_hex(entryless));
    Ok(())
}

#[test]
fn captured_archive_materializes_without_an_extracted_source_tree() -> Result<(), String> {
    let fixture = FixtureBuilder::root()?;
    let text = ENTRIES.as_bytes();
    let entries = [("src/lib.rs", text), ("Cargo.toml", b"")];
    let (archive_path, checksum) = archive(fixture.path(), &entries)?;
    let bytes = fs::read(archive_path).map_err(|error| error.to_string())?;
    let lock = LockPackage {
        version: "0.36.1".into(),
        checksum,
        ..LockPackage::default()
    };
    let (files, symbols, spans, _, unresolved) = captured_dependency_sources(&bytes, &lock)?;
    assert!(unresolved.is_empty(), "{unresolved:?}");
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].sha256, sha256_hex(text));
    assert_eq!(symbols.len(), 6);
    assert_eq!(spans.len(), 6);
    let mut tampered = bytes;
    tampered[0] ^= 1;
    let error = captured_dependency_sources(&tampered, &lock)
        .err()
        .ok_or("tampered capture was accepted")?;
    assert!(
        error.contains("differs from Cargo.lock checksum"),
        "{error}"
    );
    Ok(())
}

#[test]
fn captured_definition_retains_exact_ast_bytes_and_owner() -> Result<(), String> {
    let fixture = FixtureBuilder::root()?;
    let (path, checksum) = archive(fixture.path(), &[("src/lib.rs", ENTRIES.as_bytes())])?;
    let bytes = fs::read(path).map_err(|error| error.to_string())?;
    let lock = LockPackage {
        version: "0.36.1".into(),
        checksum,
        ..LockPackage::default()
    };
    let definitions = super::collect(&bytes, &lock)?;
    assert_eq!(definitions.len(), 6);
    let definition = definitions
        .get("TextEdit::multiline")
        .ok_or("missing multiline")?;
    assert_eq!(definition.path, "egui/src/lib.rs");
    assert_eq!(definition.file_sha256, sha256_hex(ENTRIES.as_bytes()));
    assert_eq!(definition.anchor.syntax.raw, "fn multiline() {}");
    assert_eq!(
        definition.anchor.syntax.sha256,
        sha256_hex(b"fn multiline() {}")
    );
    assert!(definition.anchor.impl_context.is_some());
    Ok(())
}

#[test]
fn duplicate_required_definition_is_rejected_inside_the_same_file() -> Result<(), String> {
    let fixture = FixtureBuilder::root()?;
    let source = format!("{ENTRIES} impl TextEdit {{ fn multiline() {{}} }}");
    let (path, checksum) = archive(fixture.path(), &[("src/lib.rs", source.as_bytes())])?;
    let bytes = fs::read(path).map_err(|error| error.to_string())?;
    let lock = LockPackage {
        version: "0.36.1".into(),
        checksum,
        ..LockPackage::default()
    };
    let error = super::collect(&bytes, &lock)
        .err()
        .ok_or("duplicate accepted")?;
    assert!(
        error.contains("ambiguous authenticated egui definition: TextEdit::multiline"),
        "{error}"
    );
    Ok(())
}
