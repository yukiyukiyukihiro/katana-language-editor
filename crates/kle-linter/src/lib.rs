#![deny(
    warnings,
    clippy::all,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::todo,
    clippy::unimplemented,
    clippy::dbg_macro
)]

pub mod diagnostics;
pub mod rules;
pub mod span;
pub mod syntax;
pub mod workspace;

/* WHY: 検査用のGit起動も既存のWindows表示抑止と同じ実装を通す。 */
#[cfg(test)]
#[path = "../../../tools/katana-parity-check/src/system/process.rs"]
mod system;

pub use diagnostics::{KleLintError, Violation, ViolationReport};

use std::path::Path;

pub struct KleLinter;

impl KleLinter {
    pub fn lint_workspace(root: &Path) -> Result<Vec<Violation>, KleLintError> {
        let workspace = workspace::WorkspaceModel::load(root)?;
        rules::RuleRunner::check(&workspace)
    }
}
