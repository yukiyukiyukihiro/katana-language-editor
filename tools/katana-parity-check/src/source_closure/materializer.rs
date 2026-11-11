mod preparation;
mod publication;
mod scan;

#[cfg(test)]
pub(crate) use publication::PublicationPaths;

use std::collections::{BTreeSet, VecDeque};
use std::path::{Path, PathBuf};

use super::actual_reference::{ActualReferenceBinding, ActualReferenceVerifier};
use super::branch_catalog::BranchScopeEvidence;
use super::canonical_leaf_binding::CanonicalLeafBindingEvidence;
use super::input_validation::resolve_seed_path;
use super::model::{BranchCatalogArtifact, LeafManifestArtifact, SourceClosureArtifact};
use super::operational_loader::VerifiedSourceClosureInput;
use super::profile_validation::materialize_profiles;
use super::scan_state::ScanState;
use super::source_anchor_binding::SourceAnchorEvidence;
use preparation::prepare_catalogs;

pub struct SourceClosureMaterializer;

enum AnchorCapture {
    FixedGit,
    #[cfg(test)]
    PartialFixture,
}

impl SourceClosureMaterializer {
    pub fn materialize(
        verified: &VerifiedSourceClosureInput,
        katana_root: &Path,
        artifact_dir: &Path,
    ) -> Result<PathBuf, String> {
        Self::materialize_with_capture(verified, katana_root, artifact_dir, AnchorCapture::FixedGit)
    }

    #[cfg(test)]
    pub(super) fn materialize_partial_fixture(
        verified: &VerifiedSourceClosureInput,
        katana_root: &Path,
        artifact_dir: &Path,
    ) -> Result<PathBuf, String> {
        Self::materialize_with_capture(
            verified,
            katana_root,
            artifact_dir,
            AnchorCapture::PartialFixture,
        )
    }

    fn materialize_with_capture(
        verified: &VerifiedSourceClosureInput,
        katana_root: &Path,
        artifact_dir: &Path,
        capture: AnchorCapture,
    ) -> Result<PathBuf, String> {
        CanonicalLeafBindingEvidence::verify_runtime_requirements()?;
        let binding = ActualReferenceVerifier::bind(verified, katana_root)?;
        let profiles = materialize_profiles(verified)?;
        let mut state = scan_sources(&binding)?;
        let catalogs = prepare_catalogs(profiles, &binding, &mut state)?;
        let source_bytes = catalogs.source.publication_bytes()?;
        let leaf = prepare_leaf_manifest(
            &catalogs.source,
            &source_bytes,
            &catalogs.branches,
            &state,
            binding.katana_root(),
            capture,
        )?;
        catalogs.publish(artifact_dir, &source_bytes, &leaf)
    }

    #[cfg(test)]
    pub(super) fn publish_prepared_artifacts_for_test(
        paths: &PublicationPaths<'_>,
    ) -> Result<(), String> {
        publication::publish_prepared_artifacts(paths)
    }
}

fn scan_sources(binding: &ActualReferenceBinding<'_>) -> Result<ScanState, String> {
    let mut state = ScanState::default();
    let mut discovered = binding
        .input()
        .katana_seed_paths
        .iter()
        .map(|seed| resolve_seed_path(binding.katana_root(), seed))
        .collect::<Result<VecDeque<_>, _>>()?;
    let mut seen = BTreeSet::new();
    while let Some(source_path) = discovered.pop_front() {
        scan::source(binding, source_path, &mut state, &mut discovered, &mut seen)?;
    }
    state.finalize_unscanned_targets();
    for (path, file) in &state.files {
        binding.verify_scanned_file(path, &file.sha256)?;
    }
    Ok(state)
}

fn prepare_leaf_manifest(
    source: &SourceClosureArtifact,
    source_bytes: &[u8],
    branches: &BranchCatalogArtifact,
    state: &ScanState,
    katana_root: &Path,
    capture: AnchorCapture,
) -> Result<LeafManifestArtifact, String> {
    let mut canonical_binding = CanonicalLeafBindingEvidence::build(source, branches, state)?;
    canonical_binding.branch_scopes =
        BranchScopeEvidence::capture(source, source_bytes, branches, state, katana_root)?;
    if matches!(capture, AnchorCapture::FixedGit) {
        canonical_binding.source_anchors =
            SourceAnchorEvidence::capture(source, source_bytes, katana_root)?;
    }
    Ok(LeafManifestArtifact {
        root: source.root.clone(),
        leafs: canonical_binding.project_leafs(branches)?,
        canonical_binding,
    })
}
