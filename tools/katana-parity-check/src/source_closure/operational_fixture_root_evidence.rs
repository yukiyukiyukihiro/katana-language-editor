use std::path::Path;

use super::super::super::operational_input::{
    EvidenceRef, FIXED_KATANA_REVISION, KatanaTreeEvidence, ProfileProbeInput, RootEvidence,
    RootProvenance, SourceClosureInput,
};
#[path = "operational_fixture_root_inputs.rs"]
mod inputs;
#[path = "operational_fixture_root_workspace.rs"]
mod workspace;
use inputs::{
    capture_external_ui_evidence, capture_generator_evidence, capture_katana_tree_evidence,
    capture_profile_matrix_evidence, capture_user_and_source_evidence,
};
use workspace::{WorkspaceEvidence, capture_workspace_evidence};

pub(crate) struct EvidenceRootBuilder;

impl EvidenceRootBuilder {
    pub(crate) fn make_root(
        input_dir: &Path,
        profiles: &[ProfileProbeInput],
        katana_root: &Path,
        seed_path: &str,
        tree_paths: &[&str],
    ) -> Result<RootProvenance, String> {
        let evidence = capture_root_evidence(input_dir, profiles, katana_root, tree_paths)?;
        let mut root = root_provenance(&evidence);
        let input = SourceClosureInput {
            input_schema_version: "1".into(),
            katana_seed_paths: vec![seed_path.into()],
            root: root.clone(),
            profile_probes: profiles.to_vec(),
        };
        root.release_profile_matrix_fingerprint = input.matrix_fingerprint();
        Ok(root)
    }
}

struct CapturedEvidenceParts {
    revision: EvidenceRef,
    katana_tree: Vec<KatanaTreeEvidence>,
    external_ui: Vec<EvidenceRef>,
    user: EvidenceRef,
    source_universe: EvidenceRef,
    requirement_source_aliases: EvidenceRef,
    workspace: WorkspaceEvidence,
    matrix: Vec<EvidenceRef>,
    generator_binary: EvidenceRef,
    generator_schema: EvidenceRef,
}

fn capture_root_evidence(
    input_dir: &Path,
    profiles: &[ProfileProbeInput],
    katana_root: &Path,
    tree_paths: &[&str],
) -> Result<RootEvidence, String> {
    let (revision, katana_tree) = capture_katana_tree_evidence(input_dir, katana_root, tree_paths)?;
    let external_ui = capture_external_ui_evidence(input_dir, katana_root)?;
    let (user, source_universe, requirement_source_aliases) =
        capture_user_and_source_evidence(input_dir)?;
    let workspace = capture_workspace_evidence(input_dir)?;
    let matrix = capture_profile_matrix_evidence(input_dir, profiles)?;
    let (generator_binary, generator_schema) = capture_generator_evidence(input_dir)?;
    Ok(assemble_root_evidence(CapturedEvidenceParts {
        revision,
        katana_tree,
        external_ui,
        user,
        source_universe,
        requirement_source_aliases,
        workspace,
        matrix,
        generator_binary,
        generator_schema,
    }))
}

fn assemble_root_evidence(parts: CapturedEvidenceParts) -> RootEvidence {
    let (user, source_universe, requirement_source_aliases) = source_evidence(
        parts.user,
        parts.source_universe,
        parts.requirement_source_aliases,
    );
    RootEvidence {
        katana_revision: command_evidence(parts.revision, "git rev-parse HEAD"),
        kle_revision: command_evidence(parts.workspace.kle_revision, "git rev-parse HEAD"),
        kle_worktree_status: command_evidence(
            parts.workspace.kle_worktree_status,
            "git status --porcelain=v1 --untracked-files=all",
        ),
        kuc_revision: command_evidence(parts.workspace.kuc_revision, "git rev-parse HEAD"),
        kuc_worktree_status: command_evidence(
            parts.workspace.kuc_worktree_status,
            "git status --porcelain=v1 --untracked-files=all",
        ),
        katana_tree: parts.katana_tree,
        katana_external_ui: parts.external_ui,
        user_mandated_extensions: user,
        source_universe,
        requirement_source_aliases,
        kle_tree: parts.workspace.kle_tree,
        kuc_tree: parts.workspace.kuc_tree,
        release_profile_matrix: parts.matrix,
        generator_binary: parts.generator_binary,
        generator_schema: parts.generator_schema,
    }
}

fn source_evidence(
    user: EvidenceRef,
    source_universe: EvidenceRef,
    requirement_source_aliases: EvidenceRef,
) -> (EvidenceRef, EvidenceRef, EvidenceRef) {
    (
        command_evidence(user, "docs/v0-1-0-user-mandated-leaves.json"),
        command_evidence(
            source_universe,
            "docs/v0-1-0-katana-editor-source-universe.md",
        ),
        command_evidence(
            requirement_source_aliases,
            "docs/v0-1-0-editor-requirement-source-aliases.json",
        ),
    )
}

fn command_evidence(mut evidence: EvidenceRef, command_or_source: &str) -> EvidenceRef {
    evidence.command_or_source = command_or_source.into();
    evidence
}

fn root_provenance(evidence: &RootEvidence) -> RootProvenance {
    RootProvenance {
        schema_version: "1".into(),
        katana_revision: FIXED_KATANA_REVISION.into(),
        kle_revision: "0123456789abcdef0123456789abcdef01234567".into(),
        kle_worktree_clean: true,
        kuc_revision: "89abcdef0123456789abcdef0123456789abcdef".into(),
        kuc_worktree_clean: true,
        katana_tree_fingerprint: KatanaTreeEvidence::set_fingerprint(&evidence.katana_tree),
        katana_external_ui_fingerprint: EvidenceRef::set_fingerprint(&evidence.katana_external_ui),
        user_mandated_extensions_fingerprint: evidence.user_mandated_extensions.sha256.clone(),
        source_universe_fingerprint: evidence.source_universe.sha256.clone(),
        requirement_source_aliases_fingerprint: evidence.requirement_source_aliases.sha256.clone(),
        kle_tree_fingerprint: EvidenceRef::set_fingerprint(&evidence.kle_tree),
        kuc_tree_fingerprint: EvidenceRef::set_fingerprint(&evidence.kuc_tree),
        release_profile_matrix_fingerprint: String::new(),
        generator_fingerprint: EvidenceRef::set_fingerprint(&[
            evidence.generator_binary.clone(),
            evidence.generator_schema.clone(),
        ]),
        generated_at_utc: "2026-08-20T12:34:56Z".into(),
        evidence: evidence.clone(),
    }
}
