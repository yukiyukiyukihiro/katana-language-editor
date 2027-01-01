use std::path::{Component, Path};

use super::authority::PinnedGitSourceAuthority;

impl PinnedGitSourceAuthority {
    pub(super) fn checked_components(path: &str) -> Result<Vec<&str>, String> {
        if path.is_empty()
            || path.starts_with('/')
            || path.contains('\\')
            || path.contains(':')
            || path.bytes().any(|byte| byte.is_ascii_control())
        {
            return Err(
                "Git source path contains an absolute, platform-specific, or control component"
                    .into(),
            );
        }
        let components = path.split('/').collect::<Vec<_>>();
        if components
            .iter()
            .any(|part| part.is_empty() || *part == "." || *part == "..")
        {
            return Err("Git source path has an empty or traversal component".into());
        }
        if Path::new(path)
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
        {
            return Err("Git source path is not a sequence of normal components".into());
        }
        Ok(components)
    }

    pub(super) fn reject_control_files(git_dir: &Path) -> Result<(), String> {
        for name in ["commondir", "info/grafts", "objects/info/alternates"] {
            Self::reject_redirection_file(git_dir, name)?;
        }
        for name in ["info", "objects/info", "objects/pack"] {
            Self::verify_object_directory(git_dir, name)?;
        }
        Ok(())
    }

    fn reject_redirection_file(git_dir: &Path, name: &str) -> Result<(), String> {
        let path = git_dir.join(name);
        match std::fs::symlink_metadata(&path) {
            Ok(_) => Err(format!(
                "unsupported Git object redirection file exists: {}",
                path.display()
            )),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(format!(
                "cannot inspect Git control file {}: {error}",
                path.display()
            )),
        }
    }

    fn verify_object_directory(git_dir: &Path, name: &str) -> Result<(), String> {
        let path = git_dir.join(name);
        match std::fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => {
                Err(format!(
                    "Git object directory is not a real directory: {}",
                    path.display()
                ))
            }
            Ok(_) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(format!(
                "cannot inspect Git object directory {}: {error}",
                path.display()
            )),
        }
    }
}
