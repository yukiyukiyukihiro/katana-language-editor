use std::path::{Path, PathBuf};

use super::PublicationPaths;
use crate::source_closure::model::{
    ACTION_ORIGINS_ARTIFACT, BRANCH_CATALOG_ARTIFACT, CONTEXT_MENU_TARGET_MANIFEST_ARTIFACT,
    LEAF_MANIFEST_ARTIFACT, SOURCE_CLOSURE_ARTIFACT, SOURCE_DERIVED_NATIVE_TARGET_ARTIFACT,
};

struct ArtifactPath {
    temporary: PathBuf,
    output: PathBuf,
}

impl ArtifactPath {
    fn new(directory: &Path, name: &str) -> Self {
        Self {
            temporary: directory.join(format!(".{name}.{}.tmp", std::process::id())),
            output: directory.join(name),
        }
    }
}

pub(super) struct ArtifactLocations {
    source: ArtifactPath,
    branch: ArtifactPath,
    action: ArtifactPath,
    leaf: ArtifactPath,
    native_target: ArtifactPath,
    context_menu: ArtifactPath,
}

impl ArtifactLocations {
    pub(super) fn new(directory: &Path) -> Self {
        Self {
            source: ArtifactPath::new(directory, SOURCE_CLOSURE_ARTIFACT),
            branch: ArtifactPath::new(directory, BRANCH_CATALOG_ARTIFACT),
            action: ArtifactPath::new(directory, ACTION_ORIGINS_ARTIFACT),
            leaf: ArtifactPath::new(directory, LEAF_MANIFEST_ARTIFACT),
            native_target: ArtifactPath::new(directory, SOURCE_DERIVED_NATIVE_TARGET_ARTIFACT),
            context_menu: ArtifactPath::new(directory, CONTEXT_MENU_TARGET_MANIFEST_ARTIFACT),
        }
    }

    pub(super) fn require_absent(&self) -> Result<(), String> {
        for output in [
            &self.source.temporary,
            &self.branch.temporary,
            &self.action.temporary,
            &self.leaf.temporary,
            &self.native_target.temporary,
            &self.context_menu.temporary,
        ] {
            if output.exists() {
                return Err(format!(
                    "refusing to overwrite immutable source-closure artifact: {}",
                    output.display()
                ));
            }
        }
        Ok(())
    }

    pub(super) fn as_publication_paths(&self) -> PublicationPaths<'_> {
        PublicationPaths {
            source_temp: &self.source.temporary,
            source_output: &self.source.output,
            branch_temp: &self.branch.temporary,
            branch_output: &self.branch.output,
            action_temp: &self.action.temporary,
            action_output: &self.action.output,
            leaf_temp: &self.leaf.temporary,
            leaf_output: &self.leaf.output,
            native_target_temp: &self.native_target.temporary,
            native_target_output: &self.native_target.output,
            context_menu_temp: &self.context_menu.temporary,
            context_menu_output: &self.context_menu.output,
        }
    }

    pub(super) fn source_output(self) -> PathBuf {
        self.source.output
    }
}
