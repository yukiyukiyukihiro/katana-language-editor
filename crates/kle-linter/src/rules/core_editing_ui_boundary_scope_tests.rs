use super::CoreEditingUiBoundaryRule;
use crate::workspace::WorkspaceModel;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static FIXTURE_SEQUENCE: AtomicU64 = AtomicU64::new(0);
const CORE_SOURCE: &str = "crates/katana-language-editor/src";
const FILESYSTEM_SOURCE: &str = "fn read() { let _ = std::fs::read(\"x\"); }";

#[test]
fn workspace_rule_rejects_io_in_nonsemantic_core_sources() -> Result<(), Box<dyn std::error::Error>>
{
    let fixture = Fixture::new()?;
    let sources = [
        ("clipboard.rs", FILESYSTEM_SOURCE),
        (
            "legacy_contract.rs",
            "use std as platform; fn read() { let _ = platform::fs::read(\"x\"); }",
        ),
        ("utility/backend.rs", "use r#arboard as system_clipboard;"),
    ];
    for (name, source) in sources {
        fixture.write(&format!("{CORE_SOURCE}/{name}"), source)?;
    }
    let workspace = WorkspaceModel::load(&fixture.root)?;
    assert_eq!(workspace.rust_files().len(), sources.len());
    let violations = CoreEditingUiBoundaryRule::check(&workspace)?;
    for (name, _) in sources {
        let path = fixture.root.join(CORE_SOURCE).join(name);
        assert!(
            violations.iter().any(|violation| violation.file == path),
            "accepted: {name}"
        );
    }
    Ok(())
}

#[test]
fn workspace_rule_allows_nonsemantic_memory_io_and_legacy_ui_dto()
-> Result<(), Box<dyn std::error::Error>> {
    let fixture = Fixture::new()?;
    fixture.write(
        &format!("{CORE_SOURCE}/legacy_contract.rs"),
        "use std::io::Cursor; use std::sync::Arc; use std::path::Path; mod clipboard { pub struct ClipboardBackend; } pub use clipboard::ClipboardBackend; struct UiCaretGeometry { font_size: usize } fn pure() { let _ = Cursor::new(Vec::<u8>::new()); }",
    )?;
    let workspace = WorkspaceModel::load(&fixture.root)?;
    assert_eq!(workspace.rust_files().len(), 1);
    assert!(CoreEditingUiBoundaryRule::check(&workspace)?.is_empty());
    Ok(())
}

#[test]
fn workspace_rule_preserves_host_adapter_storybook_and_linter_io()
-> Result<(), Box<dyn std::error::Error>> {
    let fixture = Fixture::new()?;
    let roots = [
        "crates/katana-language-editor-egui/src",
        "crates/katana-language-editor-floem/src",
        "tools/kle-storybook-host/src",
        "tools/kle-storybook/src",
        "tools/kle-storybook/tests",
        "crates/kle-linter/src",
        "crates/kle-linter/tests",
    ];
    for root in roots {
        fixture.write(&format!("{root}/clipboard.rs"), FILESYSTEM_SOURCE)?;
    }
    let workspace = WorkspaceModel::load(&fixture.root)?;
    assert_eq!(workspace.rust_files().len(), roots.len());
    assert!(CoreEditingUiBoundaryRule::check(&workspace)?.is_empty());
    Ok(())
}

struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn new() -> io::Result<Self> {
        let sequence = FIXTURE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        for attempt in 0..100 {
            let root = std::env::temp_dir().join(format!(
                "kle-core-io-scope-{}-{sequence}-{attempt}",
                std::process::id()
            ));
            match fs::create_dir(&root) {
                Ok(()) => return Ok(Self { root }),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            }
        }
        Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "fixture path collision",
        ))
    }

    fn write(&self, relative: &str, source: &str) -> io::Result<()> {
        let path = self.root.join(relative);
        let parent = path
            .parent()
            .ok_or_else(|| io::Error::other("fixture parent missing"))?;
        fs::create_dir_all(parent)?;
        fs::write(path, source)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}
