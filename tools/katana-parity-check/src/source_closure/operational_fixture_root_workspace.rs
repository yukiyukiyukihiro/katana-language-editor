use std::path::Path;

use crate::source_closure::{
    operational_fixture_write::write_evidence, operational_input::EvidenceRef,
};

pub(super) struct WorkspaceEvidence {
    pub(super) kle_tree: Vec<EvidenceRef>,
    pub(super) kuc_tree: Vec<EvidenceRef>,
    pub(super) kle_revision: EvidenceRef,
    pub(super) kle_worktree_status: EvidenceRef,
    pub(super) kuc_revision: EvidenceRef,
    pub(super) kuc_worktree_status: EvidenceRef,
}

pub(super) fn capture_workspace_evidence(input_dir: &Path) -> Result<WorkspaceEvidence, String> {
    let (kle_tree, kuc_tree) = capture_workspace_trees(input_dir)?;
    let (kle_revision, kle_worktree_status, kuc_revision, kuc_worktree_status) =
        capture_workspace_revisions(input_dir)?;
    Ok(WorkspaceEvidence {
        kle_tree,
        kuc_tree,
        kle_revision,
        kle_worktree_status,
        kuc_revision,
        kuc_worktree_status,
    })
}

type WorkspaceTrees = (Vec<EvidenceRef>, Vec<EvidenceRef>);

fn capture_workspace_trees(input_dir: &Path) -> Result<WorkspaceTrees, String> {
    let kle_tree = vec![write_evidence(
        input_dir,
        "raw/provenance/kle-tree.txt",
        b"kle source tree bytes",
    )?];
    let kuc_tree = vec![write_evidence(
        input_dir,
        "raw/provenance/kuc-tree.txt",
        b"kuc source tree bytes",
    )?];
    Ok((kle_tree, kuc_tree))
}

fn capture_workspace_revisions(
    input_dir: &Path,
) -> Result<(EvidenceRef, EvidenceRef, EvidenceRef, EvidenceRef), String> {
    let kle_revision = write_evidence(
        input_dir,
        "raw/provenance/kle-revision.txt",
        b"0123456789abcdef0123456789abcdef01234567\n",
    )?;
    let kle_worktree_status =
        write_evidence(input_dir, "raw/provenance/kle-worktree-status.txt", b"")?;
    let kuc_revision = write_evidence(
        input_dir,
        "raw/provenance/kuc-revision.txt",
        b"89abcdef0123456789abcdef0123456789abcdef\n",
    )?;
    let kuc_worktree_status =
        write_evidence(input_dir, "raw/provenance/kuc-worktree-status.txt", b"")?;
    Ok((
        kle_revision,
        kle_worktree_status,
        kuc_revision,
        kuc_worktree_status,
    ))
}
