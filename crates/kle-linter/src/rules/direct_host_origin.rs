use crate::diagnostics::{KleLintError, Violation};
use crate::workspace::WorkspaceModel;
use std::path::Path;
use syn::visit::Visit;

use super::host_origin_resolution as origins;
use visitor::Visitor;

mod visitor;

const UI_ROOTS: &[&str] = &[
    "tools/kle-storybook-host/src/projection/",
    "tools/kle-storybook-host/src/projection.rs",
    "tools/kle-storybook-host/src/workspace_owner/projection/",
    "tools/kle-storybook-host/src/workspace_owner/projection.rs",
    "tools/kle-storybook-host/src/history_input/",
    "tools/kle-storybook-host/src/history_input.rs",
];

pub(super) struct DirectHostOriginRule;

impl DirectHostOriginRule {
    pub(super) fn check(workspace: &WorkspaceModel) -> Result<Vec<Violation>, KleLintError> {
        let mut violations = Vec::new();
        for file in workspace.rust_files() {
            let relative = file.path().strip_prefix(workspace.root()).map_err(|_| {
                KleLintError::WorkspaceRoot {
                    path: file.path().to_path_buf(),
                }
            })?;
            if !is_target(relative) {
                continue;
            }
            let mut visitor = Visitor::new(
                file.path().to_path_buf(),
                origins::Origins::from_file(file.syntax()),
            );
            visitor.visit_file(file.syntax());
            violations.extend(visitor.violations);
        }
        Ok(violations)
    }
}

fn is_target(relative: &Path) -> bool {
    UI_ROOTS.iter().any(|scope| relative.starts_with(scope))
        && !is_test_file(&relative.to_string_lossy().replace('\\', "/"))
}

fn is_test_file(relative: &str) -> bool {
    relative.split('/').any(|part| part == "tests")
        || relative.rsplit('/').next().is_some_and(|name| {
            name == "tests.rs"
                || name
                    .strip_suffix(".rs")
                    .is_some_and(|stem| stem.ends_with("_tests"))
        })
}

#[cfg(test)]
#[path = "direct_host_origin_tests.rs"]
mod tests;
