use super::super::{AuthoringHostBoundaryRule, WorkspaceModel};
use std::fs;
use std::io;
use std::sync::atomic::{AtomicU64, Ordering};

static FIXTURE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[test]
fn workspace_load_allows_neutral_editing_markdown_and_search_semantics()
-> Result<(), Box<dyn std::error::Error>> {
    let fixture = Fixture::new()?;
    for (path, source) in [
        (
            "editing/cursor.rs",
            "pub struct CursorSelection { pub cursor: usize, pub selection: Option<(usize, usize)>, pub anchor: usize }",
        ),
        (
            "markdown/markdown.rs",
            "pub enum CodeBlockKind { Fenced, Indented } pub fn markdown_transform(input: &str) -> String { input.trim().to_owned() }",
        ),
        (
            "search/query.rs",
            "pub fn apply_markdown_search(query: &str, range: usize) -> (&str, usize) { (query, range) }",
        ),
    ] {
        fixture.write(&format!("crates/katana-language-editor/src/{path}"), source)?;
    }
    let workspace = WorkspaceModel::load(&fixture.root)?;
    assert_eq!(workspace.rust_files().len(), 3);
    assert!(AuthoringHostBoundaryRule::check(&workspace)?.is_empty());
    Ok(())
}

#[test]
fn workspace_load_rejects_ui_ownership_in_neutral_semantic_roots()
-> Result<(), Box<dyn std::error::Error>> {
    for (path, source) in [
        (
            "editing/commands.rs",
            "pub fn dispatch() { let _ = AppAction::AuthorMarkdown; }",
        ),
        (
            "markdown/popup.rs",
            "pub struct MarkdownPopupState { pub selected_range: usize }",
        ),
        ("search/menu.rs", "pub fn search_menu_lifecycle() {}"),
        ("editing/control.rs", "pub struct EditorAuthoringControl;"),
        (
            "markdown/toolbar.rs",
            "pub struct AuthoringToolbar { pub visible: bool }",
        ),
        (
            "editing/save.rs",
            "pub enum AppAction { Save } pub fn save() { let _ = AppAction::Save; }",
        ),
        ("editing/action_alias.rs", "pub type AppAction = String;"),
    ] {
        assert_rejected(path, source)?;
    }
    Ok(())
}

fn assert_rejected(path: &str, source: &str) -> Result<(), Box<dyn std::error::Error>> {
    let fixture = Fixture::new()?;
    fixture.write(&format!("crates/katana-language-editor/src/{path}"), source)?;
    let workspace = WorkspaceModel::load(&fixture.root)?;
    let violations = AuthoringHostBoundaryRule::check(&workspace)?;
    assert!(
        violations
            .iter()
            .any(|violation| violation.file.ends_with(path)),
        "accepted UI ownership at {path}: {violations:?}"
    );
    Ok(())
}

#[test]
fn workspace_load_allows_control_character_semantics() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = Fixture::new()?;
    fixture.write(
        "crates/katana-language-editor/src/markdown/characters.rs",
        "pub fn is_control_character(character: char) -> bool { character.is_control() }",
    )?;
    let workspace = WorkspaceModel::load(&fixture.root)?;
    assert!(AuthoringHostBoundaryRule::check(&workspace)?.is_empty());
    Ok(())
}

struct Fixture {
    root: std::path::PathBuf,
}

impl Fixture {
    fn new() -> io::Result<Self> {
        let sequence = FIXTURE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        for attempt in 0..100 {
            let root = std::env::temp_dir().join(format!(
                "kle-authoring-host-boundary-{}-{sequence}-{attempt}",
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
            .ok_or_else(|| io::Error::other("missing fixture parent"))?;
        fs::create_dir_all(parent)?;
        fs::write(path, source)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}
