use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use super::operational_input::FIXED_KATANA_REVISION;
use crate::system::ProcessService;

#[path = "fixed_reference/authority.rs"]
mod authority;
#[path = "fixed_reference/directory.rs"]
mod directory;
#[path = "fixed_reference/path.rs"]
mod path;
#[path = "fixed_reference/sealing.rs"]
mod sealing;
#[path = "fixed_reference/tree.rs"]
mod tree;

const KATANA_REFERENCE_REPOSITORY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../katana");

#[path = "fixed_reference/sdk_source_root.rs"]
mod sdk_source_root;
pub(in crate::source_closure) use sdk_source_root::SdkSourceRoot;

pub(super) fn fixed_reference_root() -> Result<&'static Path, String> {
    static CACHE: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    match CACHE.get_or_init(build_fixed_reference_root) {
        Ok(path) => Ok(path.as_path()),
        Err(error) => Err(error.clone()),
    }
}

fn build_fixed_reference_root() -> Result<PathBuf, String> {
    let destination = fixed_reference_temp_parent().join(format!(
        "kpc-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|error| format!("fixed reference clock failed: {error}"))?
            .as_nanos()
    ));
    create_fixed_reference_checkout(&destination)?;
    let canonical = destination
        .canonicalize()
        .map_err(|error| format!("fixed reference root canonicalize failed: {error}"))?;
    seal_read_only(&canonical)?;
    authority::PinnedGitSourceAuthority::production(&canonical)?
        .verify_checkout_file(&canonical, "Cargo.lock")?;
    Ok(canonical)
}

fn fixed_reference_temp_parent() -> PathBuf {
    std::env::var_os("RUNNER_TEMP")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
}

fn create_fixed_reference_checkout(destination: &Path) -> Result<(), String> {
    let source = fixed_reference_source()?;
    let clone = clone_command(&source, destination)
        .output()
        .map_err(|error| format!("fixed reference clone failed to start: {error}"))?;
    if !clone.status.success() {
        return Err(format!(
            "fixed reference clone failed: {}",
            String::from_utf8_lossy(&clone.stderr).trim()
        ));
    }
    let checkout = switch_command(destination)
        .output()
        .map_err(|error| format!("fixed reference checkout failed to start: {error}"))?;
    if !checkout.status.success() {
        return Err(format!(
            "fixed reference checkout failed: {}",
            String::from_utf8_lossy(&checkout.stderr).trim()
        ));
    }
    Ok(())
}

#[cfg(test)]
pub(super) fn create_test_fixed_reference_checkout(destination: &Path) -> Result<(), String> {
    create_fixed_reference_checkout(destination)
}

fn fixed_reference_source() -> Result<PathBuf, String> {
    let source = std::env::var_os("KATANA_REPO")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(KATANA_REFERENCE_REPOSITORY));
    validate_fixed_reference_source(&source)?;
    source.canonicalize().map_err(|error| {
        format!(
            "fixed reference source canonicalize failed for {}: {error}",
            source.display()
        )
    })
}

fn validate_fixed_reference_source(source: &Path) -> Result<(), String> {
    let source_text = source.to_string_lossy();
    if source_text.starts_with('-') || source_text.contains("://") {
        return Err(format!(
            "fixed reference source must be a local path: {}",
            source.display()
        ));
    }
    if !source.is_dir() {
        return Err(format!(
            "fixed reference source is not a local directory: {}",
            source.display()
        ));
    }
    Ok(())
}

fn git_command() -> Command {
    let mut command = ProcessService::create_command("git");
    for (key, _) in std::env::vars_os().filter(|(key, _)| is_git_environment_key(key)) {
        command.env_remove(key);
    }
    command
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", null_device())
        .env("GIT_CONFIG_SYSTEM", null_device())
        .env("GIT_NO_REPLACE_OBJECTS", "1")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_OBJECT_DIRECTORY")
        .env_remove("GIT_ALTERNATE_OBJECT_DIRECTORIES")
        .env_remove("GIT_COMMON_DIR")
        .env_remove("GIT_CONFIG_COUNT")
        .env_remove("GIT_CONFIG_PARAMETERS")
        .env_remove("GIT_TRACE");
    command
}

fn is_git_environment_key(key: &std::ffi::OsStr) -> bool {
    const GIT_ENVIRONMENT_PREFIX: &[u8] = b"GIT_";

    key.as_encoded_bytes()
        .get(..GIT_ENVIRONMENT_PREFIX.len())
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(GIT_ENVIRONMENT_PREFIX))
}

fn null_device() -> &'static str {
    if cfg!(windows) { "NUL" } else { "/dev/null" }
}

fn clone_command(source: &Path, destination: &Path) -> Command {
    let mut command = git_command();
    command
        .args([
            "clone",
            "--quiet",
            "--no-checkout",
            "--no-local",
            "--template=",
        ])
        .arg("--")
        .arg(source)
        .arg(destination);
    command
}

fn switch_command(destination: &Path) -> Command {
    let mut command = git_command();
    command
        .args(["-c", "core.longpaths=true", "-C"])
        .arg(destination)
        .args(["switch", "--quiet", "--detach", FIXED_KATANA_REVISION]);
    command
}

fn seal_read_only(root: &Path) -> Result<(), String> {
    sealing::ReferenceSealer::seal_read_only(root)
}

#[cfg(test)]
#[path = "fixed_reference_command_tests.rs"]
mod command_tests;

#[cfg(all(test, unix))]
#[path = "fixed_reference_tests.rs"]
mod tests;
