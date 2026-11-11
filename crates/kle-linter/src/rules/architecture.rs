use crate::diagnostics::{KleLintError, Violation};
use crate::workspace::WorkspaceModel;

use super::egui_duplication::EguiDuplicationRule;
use super::manifest_boundary::ManifestBoundaryRule;

pub const LIB_CRATE: &str = "crates/katana-language-editor";
pub const EGUI_CRATE: &str = "crates/katana-language-editor-egui";
pub const FLOEM_CRATE: &str = "crates/katana-language-editor-floem";
pub const STORYBOOK_HOST_CRATE: &str = "tools/kle-storybook-host";

pub struct ArchitectureRule;

impl ArchitectureRule {
    pub fn check(workspace: &WorkspaceModel) -> Result<Vec<Violation>, KleLintError> {
        let mut violations = Vec::new();
        let root_source = workspace.root().join("src");
        violations.extend(workspace.rust_files().iter()
            .filter(|file| file.is_under(&root_source))
            .map(|file| {
                Violation::new(
                    file.path().to_path_buf(),
                    1,
                    1,
                    "source-outside-package",
                    "Rust source must belong to a workspace package, not the virtual workspace root.",
                )
            }));
        violations.extend(ManifestBoundaryRule::check(workspace.root())?);
        violations.extend(EguiDuplicationRule::check(workspace));
        Ok(violations)
    }
}
