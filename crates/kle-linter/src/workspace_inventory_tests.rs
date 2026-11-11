use super::WorkspaceModel;
use crate::system::ProcessService;
use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};

const DISPLAY_PATH_LIMIT: usize = 10;

#[test]
fn ast_linter_covers_every_existing_declared_root_rust_source() -> io::Result<()> {
    let root = actual_root()?;
    let inventory = git_inventory(&root)?;
    let expected = expected_sources(&root, &inventory)?;
    let loaded = loaded_paths(&root)?;
    validate_coverage(&expected, &loaded)?;
    eprintln!(
        "declared-root AST inventory: expected={}, loaded={}",
        expected.len(),
        loaded.len()
    );
    Ok(())
}

fn actual_root() -> io::Result<PathBuf> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .ok_or_else(|| io::Error::other("manifest must be two levels below repository root"))
}

fn git_inventory(root: &Path) -> io::Result<Vec<PathBuf>> {
    let output = ProcessService::create_command("rtk")
        .args(["proxy", "git", "-C"])
        .arg(root)
        .args([
            "ls-files",
            "--cached",
            "--others",
            "--exclude-standard",
            "-z",
        ])
        .output()?;
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "git inventory failed: {}",
            output.status
        )));
    }
    parse_git_inventory(&output.stdout).map_err(io::Error::other)
}

fn loaded_paths(root: &Path) -> io::Result<Vec<PathBuf>> {
    let model = WorkspaceModel::load(root).map_err(io::Error::other)?;
    model
        .rust_files()
        .iter()
        .map(|file| {
            file.path()
                .strip_prefix(root)
                .map(Path::to_path_buf)
                .map_err(io::Error::other)
        })
        .collect()
}

fn parse_git_inventory(bytes: &[u8]) -> Result<Vec<PathBuf>, String> {
    if bytes.is_empty() || bytes.last() != Some(&0) {
        return Err("inventory must be nonempty and NUL-terminated".to_owned());
    }
    bytes[..bytes.len() - 1]
        .split(|byte| *byte == 0)
        .map(|entry| {
            if entry.is_empty() {
                return Err("inventory contains an empty path".to_owned());
            }
            let path = std::str::from_utf8(entry).map_err(|error| error.to_string())?;
            Ok(PathBuf::from(path))
        })
        .collect()
}

fn expected_sources(root: &Path, inventory: &[PathBuf]) -> io::Result<HashSet<PathBuf>> {
    let target_roots = WorkspaceModel::target_roots(root)
        .into_iter()
        .map(|(path, _)| path.strip_prefix(root).map(Path::to_path_buf))
        .collect::<Result<Vec<_>, _>>()
        .map_err(io::Error::other)?;
    let mut expected = HashSet::new();
    for relative in inventory {
        if relative.extension() != Some(OsStr::new("rs"))
            || !target_roots
                .iter()
                .any(|target| relative.starts_with(target))
        {
            continue;
        }
        match std::fs::metadata(root.join(relative)) {
            Ok(metadata) if metadata.is_file() => {
                expected.insert(relative.clone());
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    Ok(expected)
}

fn duplicate_paths(loaded: &[PathBuf]) -> Vec<PathBuf> {
    let mut counts = HashMap::new();
    for path in loaded {
        *counts.entry(path).or_insert(0usize) += 1;
    }
    counts
        .iter()
        .filter(|(_, count)| **count > 1)
        .map(|(path, _)| (*path).clone())
        .collect()
}

fn validate_coverage(expected: &HashSet<PathBuf>, loaded: &[PathBuf]) -> io::Result<()> {
    if expected.is_empty() || loaded.is_empty() {
        return Err(io::Error::other(
            "expected or loaded source inventory is empty",
        ));
    }
    let duplicates = duplicate_paths(loaded);
    let loaded_set: HashSet<_> = loaded.iter().collect();
    let missing: Vec<_> = expected
        .iter()
        .filter(|path| !loaded_set.contains(path))
        .cloned()
        .collect();
    if duplicates.is_empty() && missing.is_empty() {
        return Ok(());
    }
    Err(io::Error::other(format!(
        "source coverage failed: expected={}, loaded={}, missing={} {:?}, duplicates={} {:?}",
        expected.len(),
        loaded.len(),
        missing.len(),
        bounded_paths(&missing),
        duplicates.len(),
        bounded_paths(&duplicates)
    )))
}

fn bounded_paths(paths: &[PathBuf]) -> Vec<&Path> {
    paths
        .iter()
        .take(DISPLAY_PATH_LIMIT)
        .map(PathBuf::as_path)
        .collect()
}

#[test]
fn ast_linter_inventory_validator_accepts_complete_unique_sources() -> io::Result<()> {
    let path = PathBuf::from("crates/kle-linter/src/lib.rs");
    let loaded = [path.clone(), PathBuf::from("src/ignored-but-checked.rs")];
    validate_coverage(&HashSet::from([path]), &loaded)
}

#[test]
fn ast_linter_inventory_validator_rejects_invalid_nul_sequence() {
    assert!(parse_git_inventory(b"src/lib.rs\0\0").is_err());
    assert!(parse_git_inventory(b"src/lib.rs").is_err());
    assert!(parse_git_inventory(b"src/\xff.rs\0").is_err());
}

#[test]
fn ast_linter_inventory_validator_rejects_duplicate_loaded_paths() {
    let path = PathBuf::from("crates/kle-linter/src/lib.rs");
    let loaded = vec![path.clone(), path];
    let expected = loaded.iter().cloned().collect();
    assert!(validate_coverage(&expected, &loaded).is_err());
}

#[test]
fn ast_linter_inventory_validator_rejects_missing_expected_paths() {
    let expected = HashSet::from([PathBuf::from("crates/kle-linter/src/lib.rs")]);
    let loaded = [PathBuf::from("crates/kle-linter/src/workspace.rs")];
    assert!(validate_coverage(&expected, &loaded).is_err());
}
