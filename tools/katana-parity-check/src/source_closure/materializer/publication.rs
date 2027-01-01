use crate::source_closure::requirement_reference_catalog::semantic_membership::canonical as semantic;
pub(super) mod rename;
use std::fs;
use std::path::{Path, PathBuf};

mod locations;
mod staged_bytes;
use locations::ArtifactLocations;
use staged_bytes::StagedBytes;
#[path = "publication/preflight.rs"]
mod preflight;
use preflight::PublicationPreflight;

pub(crate) struct PublicationPaths<'a> {
    pub(crate) source_temp: &'a Path,
    pub(crate) branch_temp: &'a Path,
    pub(crate) action_temp: &'a Path,
    pub(crate) leaf_temp: &'a Path,
    pub(crate) native_target_temp: &'a Path,
    pub(crate) source_output: &'a Path,
    pub(crate) branch_output: &'a Path,
    pub(crate) action_output: &'a Path,
    pub(crate) leaf_output: &'a Path,
    pub(crate) native_target_output: &'a Path,
    pub(crate) context_menu_temp: &'a Path,
    pub(crate) context_menu_output: &'a Path,
}

pub(super) fn write_artifacts(
    artifact_dir: &Path,
    prepared: &super::PreparedArtifacts,
    validated: &semantic::ValidatedMembership,
    context: &semantic::ValidationContext,
) -> Result<PathBuf, String> {
    let (bytes, checked) = StagedBytes::validate(prepared, validated, context)?;
    let proof = bytes.issue_publication_proof(prepared, &checked)?;
    write_transaction(artifact_dir, prepared, &bytes, |paths| {
        publish_prepared_artifacts(paths, &proof)
    })
}

pub(super) fn write_collection_artifacts(
    artifact_dir: &Path,
    prepared: &super::PreparedArtifacts,
    validated: &semantic::ValidatedMembership,
    context: &semantic::ValidationContext,
) -> Result<PathBuf, String> {
    let (bytes, checked) = StagedBytes::validate(prepared, validated, context)?;
    let proof = bytes.issue_collection_proof(prepared, &checked)?;
    fs::create_dir(artifact_dir).map_err(|error| {
        format!("failed to create immutable collection staging directory: {error}")
    })?;
    write_transaction(artifact_dir, prepared, &bytes, |paths| {
        let (source, branches, leaf) = read_staged_membership_bytes(paths)?;
        proof.verify_bytes(&source, &branches, &leaf)?;
        rename::publish_transaction(paths)
    })
}

fn write_transaction(
    artifact_dir: &Path,
    prepared: &super::PreparedArtifacts,
    bytes: &StagedBytes,
    finalize: impl FnOnce(&PublicationPaths<'_>) -> Result<(), String>,
) -> Result<PathBuf, String> {
    fs::create_dir_all(artifact_dir)
        .map_err(|error| format!("failed to create source-closure artifact directory: {error}"))?;
    ensure_outputs_absent(artifact_dir)?;
    let locations = ArtifactLocations::new(artifact_dir);
    locations.require_absent()?;
    let paths = locations.as_publication_paths();
    bytes.write(prepared, &paths)?;
    finalize(&paths)?;
    Ok(locations.source_output())
}

pub(super) fn ensure_outputs_absent(artifact_dir: &Path) -> Result<(), String> {
    PublicationPreflight::ensure_outputs_absent(artifact_dir)
}

pub(super) fn publish_prepared_artifacts(
    paths: &PublicationPaths<'_>,
    proof: &semantic::SemanticPublicationProof,
) -> Result<(), String> {
    let (source, branches, leaf) = read_staged_membership_bytes(paths)?;
    proof.verify_bytes(&source, &branches, &leaf)?;
    rename::publish_transaction(paths)
}

type MembershipBytes = (Vec<u8>, Vec<u8>, Vec<u8>);

fn read_staged_membership_bytes(paths: &PublicationPaths<'_>) -> Result<MembershipBytes, String> {
    Ok((
        fs::read(paths.source_temp).map_err(|e| e.to_string())?,
        fs::read(paths.branch_temp).map_err(|e| e.to_string())?,
        fs::read(paths.leaf_temp).map_err(|e| e.to_string())?,
    ))
}

#[cfg(test)]
mod semantic_tests {
    use super::*;
    use crate::source_closure::requirement_reference_catalog::semantic_membership::canonical::tests::OpenFixture;
    #[test]
    fn direct_low_writer_rejects_open_before_any_directory_or_temp_creation() -> Result<(), String>
    {
        let context = semantic::ValidationContext::new()?;
        let fixture = OpenFixture::load(&context)?;
        let validated = fixture.validated(&context)?;
        let manifest = fixture.manifest()?;
        let root = diagnostic_output()?;
        let prepared = open_artifacts(&fixture, manifest)?;
        assert!(
            matches!(write_artifacts(&root, &prepared, &validated, &context), Err(e) if e.contains("reviewed_selection_absent"))
        );
        assert!(!root.exists());
        assert!(
            matches!(write_collection_artifacts(&root, &prepared, &validated, &context), Err(e) if e.contains("reviewed_selection_absent"))
        );
        assert!(!root.exists());
        Ok(())
    }

    #[test]
    fn open_memberships_can_be_reviewed_without_creating_publication_output() -> Result<(), String>
    {
        let context = semantic::ValidationContext::new()?;
        let fixture = OpenFixture::load(&context)?;
        let prepared = open_artifacts(&fixture, fixture.manifest()?)?;
        let review = super::super::SourceClosureMaterializer::inspect_prepared_memberships(
            prepared, &context,
        )?;
        assert!(matches!(
            review,
            semantic::CanonicalMembershipEvidence::Captured { .. }
        ));
        assert!(
            semantic::completeness_errors(&review)
                .iter()
                .any(|error| { error.contains("reviewed_selection_absent") })
        );
        Ok(())
    }

    fn diagnostic_output() -> Result<PathBuf, String> {
        Ok(std::env::temp_dir().join(format!(
            "kle-stage-b-low-writer-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|e| e.to_string())?
                .as_nanos()
        )))
    }

    fn open_artifacts(
        fixture: &OpenFixture,
        manifest: crate::source_closure::model::LeafManifestArtifact,
    ) -> Result<super::super::PreparedArtifacts, String> {
        let native = crate::source_closure::native_target::generate(
            &fixture.source.root,
            crate::source_closure::fixed_reference::fixed_reference_root()?,
        )?;
        let menu =
            crate::source_closure::context_menu_manifest::ContextMenuManifestGenerator::generate(
                &fixture.source.root,
                crate::source_closure::fixed_reference::fixed_reference_root()?,
            )?;
        let state = crate::source_closure::scan_state::ScanState::default();
        let actions = crate::source_closure::action_origins::materialize_action_origins(
            fixture.source.root.clone(),
            &state,
        );
        Ok(super::super::PreparedArtifacts {
            source: fixture.source.clone(),
            branches: fixture.branches.clone(),
            actions,
            leaf: manifest,
            native_target: native,
            context_menu: menu,
        })
    }
}
