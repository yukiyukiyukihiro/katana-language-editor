use serde::Serialize;
use std::path::Path;

use super::super::fingerprint::sha256_hex;
use super::super::model::{BranchCatalogArtifact, BranchRecord};
use super::checkout::read_and_verify;

const SOURCE_PATH: &str = "crates/katana-ui/src/views/top_bar/tab_bar/drag.rs";
const SYMBOL: &str = "impl::maybe_group_change_action";
const KIND: &str = "if_else";
const CATALOG_CONDITION: &str = "{\n                    None\n                }";
const RAW_EXCERPT: &str = "                } else {\n                    None\n                }";
const START_LINE: usize = 86;
const END_LINE: usize = 88;
const EXPECTED_BRANCH_ID: &str =
    "branch:sha256:0cdfb165827805eae737ef2df28b85cb81883a8713509f47dfacf88c0d80a206";
const EXPECTED_CATALOG_DIGEST: &str =
    "sha256:24985ff024ffe362e6f14c43385773cf5b48f57abe41618b45c31981e39a1520";

#[derive(Serialize)]
pub(super) struct ExactNoActionBranchEvidence {
    diagnostic_only: bool,
    execution_performed: bool,
    passing_claimed: bool,
    branch_id: String,
    source_path: String,
    source_symbol: String,
    branch_kind: String,
    branch_condition: String,
    branch_span_start_line: usize,
    branch_span_end_line: usize,
    branch_catalog_condition_sha256: String,
    raw_blob_excerpt: String,
    raw_blob_excerpt_sha256: String,
    raw_source_sha256: String,
}

pub(super) fn capture_exact_no_action_branch(
    root: &Path,
    catalog: &BranchCatalogArtifact,
) -> Result<ExactNoActionBranchEvidence, String> {
    let source = read_and_verify(root, SOURCE_PATH)?;
    let source_text = std::str::from_utf8(&source)
        .map_err(|error| format!("fixed source is not UTF-8: {SOURCE_PATH}: {error}"))?;
    let branch = select_branch(&catalog.branches)?;
    build_evidence(&source, source_text, branch)
}

fn build_evidence(
    source: &[u8],
    source_text: &str,
    branch: &BranchRecord,
) -> Result<ExactNoActionBranchEvidence, String> {
    let excerpt = raw_excerpt(source_text)?;
    if excerpt != RAW_EXCERPT {
        return Err("fixed same-slot source excerpt mismatch".into());
    }
    Ok(ExactNoActionBranchEvidence {
        diagnostic_only: true,
        execution_performed: false,
        passing_claimed: false,
        branch_id: branch.branch_id.clone(),
        source_path: branch.file.clone(),
        source_symbol: branch.symbol.clone(),
        branch_kind: branch.kind.clone(),
        branch_condition: branch.condition.clone(),
        branch_span_start_line: branch.span.start_line,
        branch_span_end_line: branch.span.end_line,
        branch_catalog_condition_sha256: branch.source_excerpt_sha256.clone(),
        raw_blob_excerpt_sha256: sha256_hex(excerpt.as_bytes()),
        raw_source_sha256: sha256_hex(source),
        raw_blob_excerpt: excerpt,
    })
}

fn select_branch(branches: &[BranchRecord]) -> Result<&BranchRecord, String> {
    let matches = branches
        .iter()
        .filter(|branch| {
            branch.file == SOURCE_PATH
                && branch.symbol == SYMBOL
                && branch.kind == KIND
                && branch.span.start_line == START_LINE
                && branch.span.end_line == END_LINE
        })
        .collect::<Vec<_>>();
    if matches.len() != 1 {
        return Err(format!(
            "expected one authenticated same-slot branch, found {}",
            matches.len()
        ));
    }
    let branch = matches[0];
    if branch.branch_id != EXPECTED_BRANCH_ID
        || branch.condition != CATALOG_CONDITION
        || branch.source_excerpt_sha256 != EXPECTED_CATALOG_DIGEST
    {
        return Err("authenticated same-slot branch identity or catalog digest mismatch".into());
    }
    Ok(branch)
}

fn raw_excerpt(source: &str) -> Result<String, String> {
    let lines = source.lines().collect::<Vec<_>>();
    lines
        .get(START_LINE - 1..END_LINE)
        .map(|excerpt| excerpt.join("\n"))
        .ok_or_else(|| {
            format!("fixed source span is missing: {SOURCE_PATH}:{START_LINE}-{END_LINE}")
        })
}

#[cfg(test)]
mod tests {
    use super::{
        CATALOG_CONDITION, END_LINE, EXPECTED_BRANCH_ID, EXPECTED_CATALOG_DIGEST, KIND,
        SOURCE_PATH, START_LINE, SYMBOL, build_evidence, select_branch,
    };
    use crate::source_closure::model::{BranchRecord, TextSpan};

    fn branch() -> BranchRecord {
        BranchRecord {
            branch_id: EXPECTED_BRANCH_ID.to_string(),
            file: SOURCE_PATH.to_string(),
            symbol: SYMBOL.to_string(),
            span: TextSpan {
                start_line: START_LINE,
                end_line: END_LINE,
            },
            kind: KIND.to_string(),
            condition: CATALOG_CONDITION.to_string(),
            active_profile_ids: Vec::new(),
            inactive_profile_predicates: Vec::new(),
            outcomes: Vec::new(),
            incoming_edges: Vec::new(),
            source_excerpt_sha256: EXPECTED_CATALOG_DIGEST.to_string(),
        }
    }

    #[test]
    fn rejects_missing_branch() {
        assert!(select_branch(&[]).is_err());
    }

    #[test]
    fn rejects_altered_branch_identity_or_catalog_digest() {
        let mut altered = branch();
        altered.branch_id = "branch:altered".to_string();
        assert!(select_branch(&[altered]).is_err());

        let mut altered = branch();
        altered.source_excerpt_sha256 = "sha256:altered".to_string();
        assert!(select_branch(&[altered]).is_err());

        let mut altered = branch();
        altered.condition = "Some(action)".to_string();
        assert!(select_branch(&[altered]).is_err());
    }

    #[test]
    fn rejects_duplicate_matching_branches() {
        assert!(select_branch(&[branch(), branch()]).is_err());
    }

    #[test]
    fn evidence_is_diagnostic_only_and_does_not_claim_execution() -> Result<(), String> {
        let mut lines = vec!["unrelated source"; START_LINE - 1];
        lines.extend([
            "                } else {",
            "                    None",
            "                }",
        ]);
        let source_text = lines.join("\n");
        let evidence = build_evidence(source_text.as_bytes(), &source_text, &branch())?;
        assert!(evidence.diagnostic_only);
        assert!(!evidence.execution_performed);
        assert!(!evidence.passing_claimed);
        assert_ne!(
            evidence.branch_catalog_condition_sha256,
            evidence.raw_blob_excerpt_sha256
        );
        Ok(())
    }
}
