use std::path::Path;

use super::super::super::model::{
    ACTION_ORIGINS_ARTIFACT, BRANCH_CATALOG_ARTIFACT, CONTEXT_MENU_TARGET_MANIFEST_ARTIFACT,
    LEAF_MANIFEST_ARTIFACT, SOURCE_CLOSURE_ARTIFACT, SOURCE_DERIVED_NATIVE_TARGET_ARTIFACT,
};

pub(super) struct PublicationPreflight;

impl PublicationPreflight {
    pub(super) fn ensure_outputs_absent(artifact_dir: &Path) -> Result<(), String> {
        for name in [
            SOURCE_CLOSURE_ARTIFACT,
            BRANCH_CATALOG_ARTIFACT,
            ACTION_ORIGINS_ARTIFACT,
            LEAF_MANIFEST_ARTIFACT,
            SOURCE_DERIVED_NATIVE_TARGET_ARTIFACT,
            CONTEXT_MENU_TARGET_MANIFEST_ARTIFACT,
        ] {
            let output = artifact_dir.join(name);
            if output.exists() {
                return Err(format!(
                    "refusing to overwrite immutable source-closure artifact: {}",
                    output.display()
                ));
            }
        }
        Ok(())
    }
}
