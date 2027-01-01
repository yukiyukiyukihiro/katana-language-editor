use std::path::Path;

use super::operational_input::{EvidenceRef, FULL_GIT_SHA_LENGTH};
use super::operational_output::capture_bytes;
use super::operational_process::git_output;

type CleanRevision = (Vec<u8>, String, Vec<u8>);

pub(super) struct RepositoryRevisionCapture {
    pub(super) revision: String,
    pub(super) revision_evidence: EvidenceRef,
    pub(super) worktree_status_evidence: EvidenceRef,
}

pub(super) fn capture_repository_revision(
    stage_root: &Path,
    repository_root: &Path,
    repository_name: &str,
    run_id: &str,
    evidence: &mut Vec<EvidenceRef>,
) -> Result<RepositoryRevisionCapture, String> {
    let (revision_bytes, revision, status) =
        read_clean_repository_revision(repository_root, repository_name)?;
    let (revision_evidence, worktree_status_evidence) = capture_revision_evidence(
        stage_root,
        repository_name,
        run_id,
        evidence,
        &revision_bytes,
        &status,
    )?;
    Ok(RepositoryRevisionCapture {
        revision,
        revision_evidence,
        worktree_status_evidence,
    })
}

fn read_clean_repository_revision(
    repository_root: &Path,
    repository_name: &str,
) -> Result<CleanRevision, String> {
    let revision_bytes = git_output(repository_root, &["rev-parse", "HEAD"])?;
    let revision = String::from_utf8(revision_bytes.clone())
        .map_err(|error| format!("{repository_name} revision is not UTF-8: {error}"))?
        .trim()
        .to_string();
    if !is_full_git_revision(&revision) {
        return Err(format!("{repository_name} revision is not a full Git SHA"));
    }
    let status = git_output(
        repository_root,
        &["status", "--porcelain=v1", "--untracked-files=all"],
    )?;
    if !status.is_empty() {
        return Err(format!(
            "{repository_name} worktree must be clean for source-closure provenance"
        ));
    }
    Ok((revision_bytes, revision, status))
}

fn capture_revision_evidence(
    stage_root: &Path,
    repository_name: &str,
    run_id: &str,
    evidence: &mut Vec<EvidenceRef>,
    revision_bytes: &[u8],
    status: &[u8],
) -> Result<(EvidenceRef, EvidenceRef), String> {
    let revision_evidence = capture_bytes(
        stage_root,
        &format!("provenance/{repository_name}/revision.txt"),
        revision_bytes,
        run_id,
        "read-only-local-source",
        "git rev-parse HEAD",
        evidence,
    )?;
    let worktree_status_evidence = capture_bytes(
        stage_root,
        &format!("provenance/{repository_name}/worktree-status.txt"),
        status,
        run_id,
        "read-only-local-source",
        "git status --porcelain=v1 --untracked-files=all",
        evidence,
    )?;
    Ok((revision_evidence, worktree_status_evidence))
}

pub(super) fn is_full_git_revision(value: &str) -> bool {
    value.len() == FULL_GIT_SHA_LENGTH && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}
