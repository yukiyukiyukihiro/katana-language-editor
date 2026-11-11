use crate::KleLinter;
use crate::diagnostics::KleLintError;
use crate::workspace::WorkspaceModel;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

#[path = "workspace_root_source_tests.rs"]
mod workspace_root_source_tests;

static FIXTURE_SEQUENCE: AtomicU64 = AtomicU64::new(0);
const FIXTURE_ATTEMPTS: u64 = 100;
const ARCHITECTURE_MANIFESTS: [(&str, &str); 4] = [
    (
        "Cargo.toml",
        r#"[workspace.dependencies]
floem = { git = "https://github.com/lapce/floem", rev = "0123456789012345678901234567890123456789" }
"#,
    ),
    (
        "crates/katana-language-editor/Cargo.toml",
        r#"[package]
name = "katana-language-editor"
version = "0.1.0"
"#,
    ),
    (
        "crates/katana-language-editor-egui/Cargo.toml",
        r#"[package]
name = "katana-language-editor-egui"
version = "0.1.0"

[dependencies]
katana-language-editor = "0.1.0"
"#,
    ),
    (
        "crates/katana-language-editor-floem/Cargo.toml",
        r#"[package]
name = "katana-language-editor-floem"
version = "0.1.0"

[dependencies]
katana-language-editor = "0.1.0"
floem = { workspace = true }
"#,
    ),
];

#[test]
fn added_roots_are_loaded_and_public_free_functions_are_rejected() -> io::Result<()> {
    let fixture = Fixture::new()?;
    fixture.write_architecture_manifests()?;
    let roots = [
        "tools/kle-storybook/tests",
        "tools/kle-kuc-contract-check/src",
        "tools/katana-authoring-oracle/src",
    ];
    for (index, root) in roots.iter().enumerate() {
        fixture.write(
            &format!("{root}/fixture_{index}.rs"),
            "pub fn forbidden() {}",
        )?;
    }

    assert_roots_loaded(&fixture.root, &roots)?;
    let violations = KleLinter::lint_workspace(&fixture.root)
        .map_err(|error| io::Error::other(error.to_string()))?;
    assert_public_functions_rejected(&fixture.root, &roots, &violations);
    Ok(())
}

#[test]
fn walk_errors_are_reported_as_read_failures() {
    let root = Path::new("fixture/target-root");
    let error = WorkspaceModel::walk_error(root, io::Error::other("injected walk failure"));
    assert!(matches!(
        error,
        KleLintError::Read { path, source }
            if path == root && source.kind() == io::ErrorKind::Other
                && source.to_string().contains("injected walk failure")
    ));
}

#[test]
fn root_existence_errors_are_reported_as_read_failures() {
    let root = Path::new("fixture/inaccessible-root");
    let result = WorkspaceModel::check_root_exists(
        root,
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "injected permission error",
        )),
    );
    assert!(matches!(
        result,
        Err(KleLintError::Read { path, source })
            if path == root && source.kind() == io::ErrorKind::PermissionDenied
    ));
    assert!(matches!(
        WorkspaceModel::check_root_exists(root, Ok(false)),
        Ok(false)
    ));
}

fn assert_roots_loaded(root: &Path, roots: &[&str; 3]) -> io::Result<()> {
    let workspace =
        WorkspaceModel::load(root).map_err(|error| io::Error::other(error.to_string()))?;
    let loaded: Vec<PathBuf> = workspace
        .rust_files()
        .iter()
        .map(|file| file.path().strip_prefix(root).map(Path::to_path_buf))
        .collect::<Result<_, _>>()
        .map_err(|error| io::Error::other(error.to_string()))?;
    for (index, root) in roots.iter().enumerate() {
        let expected = Path::new(root).join(format!("fixture_{index}.rs"));
        assert!(
            loaded.contains(&expected),
            "missing loaded file: {expected:?}"
        );
    }
    Ok(())
}

fn assert_public_functions_rejected(
    root: &Path,
    roots: &[&str; 3],
    violations: &[crate::Violation],
) {
    for (index, target_root) in roots.iter().enumerate() {
        let expected = Path::new(target_root).join(format!("fixture_{index}.rs"));
        assert!(
            violations.iter().any(|violation| {
                violation.rule == "public-free-function"
                    && violation
                        .file
                        .strip_prefix(root)
                        .is_ok_and(|path| path == expected)
            }),
            "missing public free function finding for {expected:?}"
        );
    }
}

struct Fixture {
    root: PathBuf,
    owned: PathBuf,
}

impl Fixture {
    fn new() -> io::Result<Self> {
        for _ in 0..FIXTURE_ATTEMPTS {
            let sequence = FIXTURE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
            let owned = std::env::temp_dir().join(format!(
                "kle-linter-workspace-{}-{sequence}",
                std::process::id()
            ));
            match fs::create_dir(&owned) {
                Ok(()) => {
                    return Ok(Self {
                        root: owned.join("workspace"),
                        owned,
                    });
                }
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
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "fixture parent missing"))?;
        fs::create_dir_all(parent)?;
        fs::write(path, source)
    }

    fn write_architecture_manifests(&self) -> io::Result<()> {
        for (path, source) in ARCHITECTURE_MANIFESTS {
            self.write(path, source)?;
        }
        Ok(())
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.owned);
    }
}
