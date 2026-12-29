use crate::physical_bootstrap_types::{LaunchRequest, RequestValidationError};
use std::path::{Path, PathBuf};

pub(crate) const TARGET_DIR_NAME: &str = "target";
pub(crate) const CONFIG_DIR_NAME: &str = "config";
impl std::fmt::Display for RequestValidationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyPath(name) => write!(formatter, "{name} path is empty"),
            Self::PathNotFound(name) => write!(formatter, "{name} path does not exist"),
            Self::NotDirectory(name) => write!(formatter, "{name} path is not a directory"),
            Self::NotFile(name) => write!(formatter, "{name} path is not a file"),
            Self::MissingCargoManifest => {
                formatter.write_str("fixed KatanA root has no Cargo.toml")
            }
            Self::MarkdownFixtureMissing => {
                formatter.write_str("workspace fixture has no Markdown file")
            }
            Self::Io(name) => write!(formatter, "I/O failed while preparing {name}"),
            Self::FixtureCreationFailed => {
                formatter.write_str("cannot create physical test fixture")
            }
            Self::WorkspacePathNotAbsolute => {
                formatter.write_str("workspace fixture path must be absolute")
            }
            Self::WorkspacePathTraversal => {
                formatter.write_str("workspace fixture path contains traversal")
            }
        }
    }
}

impl std::error::Error for RequestValidationError {}

impl LaunchRequest {
    pub(crate) fn new(
        fixed_katana_root: impl AsRef<Path>,
        sandbox_root: impl AsRef<Path>,
        workspace_fixture: impl AsRef<Path>,
    ) -> Result<Self, RequestValidationError> {
        let fixed_katana_root =
            existing_absolute_directory(fixed_katana_root.as_ref(), "fixed_katana_root")?;
        if !fixed_katana_root.join("Cargo.toml").is_file() {
            return Err(RequestValidationError::MissingCargoManifest);
        }
        let execution_sandbox = prepare_absolute_directory(sandbox_root.as_ref(), "sandbox_root")?;
        let workspace_fixture = Self::validate_workspace_fixture(workspace_fixture.as_ref())?;
        let target_dir =
            prepare_absolute_directory(&execution_sandbox.join(TARGET_DIR_NAME), "target_dir")?;
        let config_dir =
            prepare_absolute_directory(&execution_sandbox.join(CONFIG_DIR_NAME), "config_dir")?;
        Ok(Self {
            fixed_katana_root,
            execution_sandbox,
            workspace_fixture,
            target_dir,
            config_dir,
        })
    }

    fn validate_workspace_fixture(path: &Path) -> Result<PathBuf, RequestValidationError> {
        if !path.is_absolute() {
            return Err(RequestValidationError::WorkspacePathNotAbsolute);
        }
        if path
            .components()
            .any(|component| component == std::path::Component::ParentDir)
        {
            return Err(RequestValidationError::WorkspacePathTraversal);
        }
        let workspace_fixture = existing_absolute_directory(path, "workspace_fixture")?;
        if !contains_markdown_file(&workspace_fixture)? {
            return Err(RequestValidationError::MarkdownFixtureMissing);
        }
        Ok(workspace_fixture)
    }

    pub(crate) fn fixed_katana_root(&self) -> &Path {
        &self.fixed_katana_root
    }

    #[cfg(test)]
    pub(crate) fn execution_sandbox(&self) -> &Path {
        &self.execution_sandbox
    }

    pub fn workspace_fixture(&self) -> &Path {
        &self.workspace_fixture
    }
}

fn existing_absolute_directory(
    path: &Path,
    name: &'static str,
) -> Result<PathBuf, RequestValidationError> {
    if path.as_os_str().is_empty() {
        return Err(RequestValidationError::EmptyPath(name));
    }
    let absolute = absolute_path(path, name)?;
    let metadata =
        std::fs::metadata(&absolute).map_err(|_| RequestValidationError::PathNotFound(name))?;
    if !metadata.is_dir() {
        return Err(RequestValidationError::NotDirectory(name));
    }
    std::fs::canonicalize(absolute).map_err(|_| RequestValidationError::Io(name))
}

fn prepare_absolute_directory(
    path: &Path,
    name: &'static str,
) -> Result<PathBuf, RequestValidationError> {
    if path.as_os_str().is_empty() {
        return Err(RequestValidationError::EmptyPath(name));
    }
    let absolute = absolute_path(path, name)?;
    std::fs::create_dir_all(&absolute).map_err(|_| RequestValidationError::Io(name))?;
    let metadata =
        std::fs::metadata(&absolute).map_err(|_| RequestValidationError::PathNotFound(name))?;
    if !metadata.is_dir() {
        return Err(RequestValidationError::NotDirectory(name));
    }
    std::fs::canonicalize(absolute).map_err(|_| RequestValidationError::Io(name))
}

fn absolute_path(path: &Path, name: &'static str) -> Result<PathBuf, RequestValidationError> {
    if path.is_absolute() {
        return Ok(path.to_path_buf());
    }
    std::env::current_dir()
        .map(|current| current.join(path))
        .map_err(|_| RequestValidationError::Io(name))
}

fn contains_markdown_file(root: &Path) -> Result<bool, RequestValidationError> {
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        let entries = std::fs::read_dir(directory)
            .map_err(|_| RequestValidationError::Io("workspace_fixture"))?;
        for entry in entries {
            let entry = entry.map_err(|_| RequestValidationError::Io("workspace_fixture"))?;
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
                continue;
            }
            if path.extension().is_some_and(|extension| extension == "md") {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

#[cfg(test)]
#[path = "physical_bootstrap_request_tests.rs"]
mod tests;
