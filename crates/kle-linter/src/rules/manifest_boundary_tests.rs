use super::manifest_storybook_host::ManifestStorybookHostBoundary;
use crate::diagnostics::Violation;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static FIXTURE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[path = "manifest_boundary_io_tests.rs"]
mod io_tests;
#[path = "manifest_boundary_policy_tests.rs"]
mod policy_tests;

#[test]
fn independent_storybook_host_manifest_rejects_local_ui_and_text_renderers() -> io::Result<()> {
    let fixture = Fixture::new()?;
    let manifest = fixture.write(
        "tools/kle-storybook-host/Cargo.toml",
        r#"
[dependencies]
egui = "0.37"
eframe = "0.37"
font-backend = { package = "fontdb", version = "0.16" }
resvg = "0.44"
tiny_skia = "0.11"
swash = "0.2"
fontdue = "0.9"
rustybuzz = "0.14"
"#,
    )?;
    let mut violations: Vec<Violation> = Vec::new();
    ManifestStorybookHostBoundary::check(&manifest, &mut violations)
        .map_err(|error| io::Error::other(error.to_string()))?;
    assert_eq!(violations.len(), 8);
    assert!(violations.iter().all(|violation| {
        violation.rule == "storybook-host-ui-dependency" && violation.file == manifest
    }));
    Ok(())
}

#[test]
fn independent_storybook_host_manifest_allows_non_renderer_dependencies() -> io::Result<()> {
    let fixture = Fixture::new()?;
    let manifest = fixture.write(
        "tools/kle-storybook-host/Cargo.toml",
        r#"
[dependencies]
regex = "1"
katana-language-editor = { path = "../../crates/katana-language-editor" }
katana-ui-core = { version = "=0.4.2", features = ["egui", "text-raster"] }
"#,
    )?;
    let mut violations = Vec::new();
    ManifestStorybookHostBoundary::check(&manifest, &mut violations)
        .map_err(|error| io::Error::other(error.to_string()))?;
    assert!(violations.is_empty());
    Ok(())
}

struct Fixture {
    root: PathBuf,
    owned: PathBuf,
}

impl Fixture {
    fn new() -> io::Result<Self> {
        let owned = reserve()?;
        Ok(Self {
            root: owned.join("workspace"),
            owned,
        })
    }

    fn write(&self, relative: &str, source: &str) -> io::Result<PathBuf> {
        let path = self.root.join(relative);
        let parent = path
            .parent()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "fixture parent missing"))?;
        fs::create_dir_all(parent)?;
        fs::write(&path, source)?;
        Ok(path)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.owned);
    }
}

fn reserve() -> io::Result<PathBuf> {
    let sequence = FIXTURE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    for attempt in 0..100 {
        let path = std::env::temp_dir().join(format!(
            "kle-host-manifest-{}-{sequence}-{attempt}",
            std::process::id()
        ));
        match fs::create_dir(&path) {
            Ok(()) => return Ok(path),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "fixture path collision",
    ))
}

fn assert_rejected(manifest: &std::path::Path, expected: usize) -> io::Result<()> {
    let mut violations = Vec::new();
    ManifestStorybookHostBoundary::check(manifest, &mut violations)
        .map_err(|error| io::Error::other(error.to_string()))?;
    assert_eq!(violations.len(), expected);
    assert!(
        violations
            .iter()
            .all(|violation| violation.rule == "storybook-host-ui-dependency")
    );
    Ok(())
}
