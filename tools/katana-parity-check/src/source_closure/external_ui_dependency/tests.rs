use super::lock::parse_lock;
use super::*;

#[path = "tests/contract_routes.rs"]
mod contract_routes;

#[test]
fn captured_epaint_archive_rejects_the_egui_checksum() {
    let lock = br#"[[package]]
name = "egui"
version = "0.36.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"

[[package]]
name = "epaint"
version = "0.36.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
"#;
    let egui = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let epaint = "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    assert!(verify_archive_evidence_digest(lock, egui).is_ok());
    assert!(verify_epaint_archive_evidence_digest(lock, epaint).is_ok());
    assert!(verify_epaint_archive_evidence_digest(lock, egui).is_err());
}

fn lock(bytes: &[u8]) -> Result<LockPackage, String> {
    let mut unresolved = Vec::new();
    parse_lock(bytes, &mut unresolved).ok_or_else(|| {
        format!("lock fixture did not resolve a unique egui package: {unresolved:?}")
    })
}

fn source(text: &str) -> Vec<(String, String)> {
    vec![("src/editor.rs".into(), text.into())]
}

#[test]
fn identical_inputs_produce_identical_bytes() -> Result<(), Box<dyn std::error::Error>> {
    let lock_bytes = br#"[[package]]
name = "egui"
version = "0.34.0"
source = "registry+https://example.invalid/index"
checksum = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
"#;
    let (edges, unresolved) = scan_katana_sources(&source(
        "fn edit(ctx: &egui::Context) { let text_edit = TextEdit::multiline(\"x\"); text_edit.show(ui); let _ = TextEdit::load_state(); TextEdit::store_state(); let _ = Event::Paste; ctx.input_mut(|i| i.consume_shortcut(&parsed)); }",
    ));
    let first = finish(
        lock(lock_bytes)?,
        vec![],
        vec![],
        vec![],
        vec![],
        edges.clone(),
        unresolved.clone(),
    );
    let second = finish(
        lock(lock_bytes)?,
        vec![],
        vec![],
        vec![],
        vec![],
        edges,
        unresolved,
    );
    assert_eq!(serde_json::to_vec(&first)?, serde_json::to_vec(&second)?);
    Ok(())
}

#[test]
fn lock_source_and_span_mutations_change_fingerprint() -> Result<(), Box<dyn std::error::Error>> {
    let base = br#"[[package]]
name = "egui"
version = "0.34.0"
source = "registry+https://example.invalid/index"
checksum = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
"#;
    let changed_version = String::from_utf8(base.to_vec())?.replace("0.34.0", "0.34.1");
    let changed_source =
        String::from_utf8(base.to_vec())?.replace("example.invalid", "example.test");
    let (edges, unresolved) =
        scan_katana_sources(&source("fn edit() { TextEdit::multiline(\"x\"); }"));
    let first = finish(
        lock(base)?,
        vec![],
        vec![],
        vec![],
        vec![],
        edges.clone(),
        unresolved.clone(),
    );
    assert_lock_changes(&first, &changed_version, &changed_source, edges, unresolved)?;
    assert_span_change(&first, base)?;
    Ok(())
}

fn assert_lock_changes(
    first: &ExternalUiDependency,
    changed_version: &str,
    changed_source: &str,
    edges: Vec<super::super::edge_model::ExternalUiInvocationEdge>,
    unresolved: Vec<String>,
) -> Result<(), Box<dyn std::error::Error>> {
    let version = finish(
        lock(changed_version.as_bytes())?,
        vec![],
        vec![],
        vec![],
        vec![],
        edges.clone(),
        unresolved.clone(),
    );
    let registry = finish(
        lock(changed_source.as_bytes())?,
        vec![],
        vec![],
        vec![],
        vec![],
        edges,
        unresolved,
    );
    assert_ne!(first.fingerprint, version.fingerprint);
    assert_ne!(first.fingerprint, registry.fingerprint);
    Ok(())
}

fn assert_span_change(
    first: &ExternalUiDependency,
    base: &[u8],
) -> Result<(), Box<dyn std::error::Error>> {
    let (changed_edges, changed_unresolved) =
        scan_katana_sources(&source("fn edit() {\n TextEdit::multiline(\"x\");\n}"));
    let span = finish(
        lock(base)?,
        vec![],
        vec![],
        vec![],
        vec![],
        changed_edges,
        changed_unresolved,
    );
    assert_ne!(first.fingerprint, span.fingerprint);
    Ok(())
}

#[test]
fn missing_and_ambiguous_lock_packages_are_unresolved() {
    let mut unresolved = Vec::new();
    assert!(parse_lock(b"[[package]]\nname = \"other\"\n", &mut unresolved).is_none());
    assert!(unresolved.iter().any(|reason| reason.contains("missing")));
    let mut unresolved = Vec::new();
    assert!(parse_lock(b"[[package]]\nname = \"egui\"\nversion = \"1\"\n\n[[package]]\nname = \"egui\"\nversion = \"2\"\n", &mut unresolved).is_none());
    assert!(unresolved.iter().any(|reason| reason.contains("2")));
}
