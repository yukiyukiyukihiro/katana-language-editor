use std::path::{Component, Path};

use crate::source_closure::fingerprint::sha256_hex;
use crate::source_closure::model::StorybookArtifacts;
use crate::source_closure::storybook_media_validation::is_numbered_stage_png;

pub(super) fn validate_storybook_media(
    storybook_artifact_path: &Path,
    storybook: &StorybookArtifacts,
    errors: &mut Vec<String>,
) {
    let Some(artifact_root) = storybook_artifact_path.parent() else {
        errors.push("storybook-artifacts has no artifact root directory".to_string());
        return;
    };
    for artifact in &storybook.artifacts {
        validate_artifact_media(artifact_root, artifact, errors);
    }
}

fn validate_artifact_media(
    artifact_root: &Path,
    artifact: &crate::source_closure::model::StorybookArtifactEntry,
    errors: &mut Vec<String>,
) {
    let relative_path = Path::new(&artifact.media_path);
    if !valid_relative_media_path(&artifact.media_path, relative_path) {
        errors.push(format!(
            "storybook-artifacts story {} has invalid media path {}",
            artifact.story_id, artifact.media_path
        ));
        return;
    }
    let media_path = artifact_root.join(relative_path);
    if !validate_regular_media_file(&media_path, artifact, errors) {
        return;
    }
    validate_media_contents(&media_path, relative_path, artifact, errors);
}

fn valid_relative_media_path(media_path: &str, path: &Path) -> bool {
    !media_path.trim().is_empty()
        && !path.is_absolute()
        && !path.components().any(|component| {
            matches!(
                component,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        })
}

fn validate_regular_media_file(
    media_path: &Path,
    artifact: &crate::source_closure::model::StorybookArtifactEntry,
    errors: &mut Vec<String>,
) -> bool {
    let metadata = match std::fs::symlink_metadata(media_path) {
        Ok(metadata) => metadata,
        Err(error) => {
            errors.push(format!(
                "storybook-artifacts story {} media is missing {}: {error}",
                artifact.story_id,
                media_path.display()
            ));
            return false;
        }
    };
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        errors.push(format!(
            "storybook-artifacts story {} media must be a regular file: {}",
            artifact.story_id,
            media_path.display()
        ));
        return false;
    }
    true
}

fn validate_media_contents(
    media_path: &Path,
    relative_path: &Path,
    artifact: &crate::source_closure::model::StorybookArtifactEntry,
    errors: &mut Vec<String>,
) {
    match std::fs::read(media_path) {
        Ok(bytes) if !is_numbered_stage_png(relative_path, &bytes) => errors.push(format!(
            "storybook-artifacts story {} media must be a numbered PNG stage: {}",
            artifact.story_id,
            media_path.display()
        )),
        Ok(bytes) if sha256_hex(&bytes) == artifact.media_sha256 => {}
        Ok(_) => errors.push(format!(
            "storybook-artifacts story {} media hash does not match {}",
            artifact.story_id,
            media_path.display()
        )),
        Err(error) => errors.push(format!(
            "storybook-artifacts story {} media cannot be read {}: {error}",
            artifact.story_id,
            media_path.display()
        )),
    }
}
