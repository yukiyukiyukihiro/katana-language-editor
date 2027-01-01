use std::path::Path;

use super::super::model::{BranchCatalogArtifact, BranchRecord};
use super::checkout::read_and_verify;
use super::reviewed_source::{SourceEvidence, inspect_sources};

#[path = "scroll_lifecycle_sources.rs"]
mod sources;
use sources::{PATH_RESET, PREVIEW, SHELL, SOURCES};

const REQUIREMENT: &str = "scroll.search-and-jump";

#[derive(serde::Serialize)]
struct BranchEffect {
    effect: &'static str,
    source_path: &'static str,
    span: (usize, usize),
    branch_id: &'static str,
    source_excerpt_sha256: &'static str,
}

const BRANCH_EFFECTS: &[BranchEffect] = &[
    BranchEffect {
        effect: "changed_raw_path_resets_scroll_and_toc",
        source_path: PATH_RESET,
        span: (10, 13),
        branch_id: "branch:sha256:85e1427218892e2485639d8c4d2b12880ddf88be0aaa7fb1bbc3709bcf75f38e",
        source_excerpt_sha256: "sha256:a085d08d373c98ad7913b579ec3feba3f0561a3e6f9db67d80e1aecf6110afa8",
    },
    BranchEffect {
        effect: "preview_clears_ordinary_target_after_showing_active_document",
        source_path: PREVIEW,
        span: (69, 85),
        branch_id: "branch:sha256:af8c2bda8bb17dc8929be008ed43b83dfd7aaec54c54b20c84fce482541a696d",
        source_excerpt_sha256: "sha256:faa958923cc45c981bf084ae5aac2174142870fdf5edf7eddbf163a7d8b7c526",
    },
    BranchEffect {
        effect: "hidden_main_panels_skip_frame_end_target_clear",
        source_path: SHELL,
        span: (110, 112),
        branch_id: "branch:sha256:e3377ba1dc50df1a897556d0c44e14be357bb71322b0e3ded3859fde28c13be5",
        source_excerpt_sha256: "sha256:7b9cb10c317d58dfbeff303c43ae2b6ade384f969dbf0d4721cc3ad4f7ee0345",
    },
];

#[derive(serde::Serialize)]
pub(super) struct ScrollLifecycleDiagnostic {
    diagnostic_only: bool,
    execution_performed: bool,
    passing_claimed: bool,
    requirement_id: &'static str,
    branch_effects: &'static [BranchEffect],
    sources: Vec<SourceEvidence>,
}

pub(super) fn audit(
    root: &Path,
    branches: &BranchCatalogArtifact,
) -> Result<ScrollLifecycleDiagnostic, String> {
    let sources = inspect_sources(SOURCES, |path| read_and_verify(root, path))?;
    for effect in BRANCH_EFFECTS {
        effect.verify(&branches.branches)?;
    }
    Ok(ScrollLifecycleDiagnostic {
        diagnostic_only: true,
        execution_performed: false,
        passing_claimed: false,
        requirement_id: REQUIREMENT,
        branch_effects: BRANCH_EFFECTS,
        sources,
    })
}

impl BranchEffect {
    fn verify(&self, branches: &[BranchRecord]) -> Result<(), String> {
        let mut matches = branches
            .iter()
            .filter(|record| record.branch_id == self.branch_id);
        let exact = matches.next().is_some_and(|record| {
            record.file == self.source_path
                && record.kind == "if_then"
                && (record.span.start_line, record.span.end_line) == self.span
                && record.source_excerpt_sha256 == self.source_excerpt_sha256
        });
        if !exact || matches.next().is_some() {
            return Err(format!(
                "fixed scroll lifecycle branch differs: {}",
                self.effect
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source_closure::model::TextSpan;

    #[test]
    fn fixed_scroll_lifecycle_rejects_wrong_branch_kind_and_duplicate_identity() {
        let effect = &BRANCH_EFFECTS[0];
        let mut branch = BranchRecord {
            branch_id: effect.branch_id.into(),
            file: effect.source_path.into(),
            symbol: "impl::reset_scroll_for_new_active_path".into(),
            kind: "if_then".into(),
            span: TextSpan {
                start_line: effect.span.0,
                end_line: effect.span.1,
            },
            condition: String::new(),
            active_profile_ids: Vec::new(),
            inactive_profile_predicates: Vec::new(),
            outcomes: Vec::new(),
            incoming_edges: Vec::new(),
            source_excerpt_sha256: effect.source_excerpt_sha256.into(),
        };
        assert!(effect.verify(std::slice::from_ref(&branch)).is_ok());
        assert!(effect.verify(&[branch.clone(), branch.clone()]).is_err());
        branch.kind = "if".into();
        assert!(effect.verify(&[branch]).is_err());
        assert!(effect.verify(&[]).is_err());
    }
}
