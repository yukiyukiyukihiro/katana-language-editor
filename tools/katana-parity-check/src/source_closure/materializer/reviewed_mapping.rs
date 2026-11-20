use super::{EvidenceCapture, SourceClosureMaterializer, preparation, semantic};
use crate::source_closure::{
    actual_reference::ActualReferenceVerifier,
    artifact_model::{ActionOriginsArtifact, BranchCatalogArtifact, SourceClosureArtifact},
    branch_catalog::ValidatedScopeSourceBytes,
    canonical_leaf_binding::CanonicalLeafBindingEvidence,
    external_ui_dependency::captured_editor_input_entries,
    fixed_reference::SdkSourceRoot,
    generic_interaction_mapping::{
        self,
        reviewed_catalog::{ReviewedMappingCatalog, inspect_reviewed_catalog},
        reviewed_tab_popup::{ReviewedTabPopupMapping, inspect_reviewed_tab_popup},
        reviewed_text_edit::{ReviewedTextEditMapping, inspect_reviewed_text_edit},
    },
    operational_loader::VerifiedSourceClosureInput,
};
use std::path::Path;

impl SourceClosureMaterializer {
    pub(in crate::source_closure) fn inspect_search_mapping(
        verified: &VerifiedSourceClosureInput,
        katana_root: &Path,
    ) -> Result<generic_interaction_mapping::ReviewedSearchMapping, String> {
        inspect(
            verified,
            katana_root,
            |binding, branches, actions, sources, _| {
                generic_interaction_mapping::inspect_reviewed_search(
                    binding, branches, actions, sources,
                )
            },
        )
    }

    pub(in crate::source_closure) fn inspect_text_edit_mapping(
        verified: &VerifiedSourceClosureInput,
        katana_root: &Path,
    ) -> Result<ReviewedTextEditMapping, String> {
        inspect(
            verified,
            katana_root,
            |binding, branches, actions, sources, _| {
                inspect_reviewed_text_edit(binding, branches, actions, sources)
            },
        )
    }

    pub(in crate::source_closure) fn inspect_reviewed_catalog(
        verified: &VerifiedSourceClosureInput,
        katana_root: &Path,
    ) -> Result<ReviewedMappingCatalog, String> {
        let editor_input = verified
            .external_ui_archive
            .as_deref()
            .map(|archive| {
                let reference = ActualReferenceVerifier::bind(verified, katana_root)?;
                captured_editor_input_entries(&reference.read_external_ui_lock()?, archive)
            })
            .transpose()?;
        inspect(
            verified,
            katana_root,
            |binding, branches, actions, sources, closure| {
                inspect_reviewed_catalog(
                    binding,
                    branches,
                    actions,
                    sources,
                    editor_input,
                    closure,
                    |path| SdkSourceRoot::open(katana_root)?.read(path),
                )
            },
        )
    }

    pub(in crate::source_closure) fn inspect_tab_popup_mapping(
        verified: &VerifiedSourceClosureInput,
        katana_root: &Path,
    ) -> Result<ReviewedTabPopupMapping, String> {
        inspect(verified, katana_root, |binding, branches, _, sources, _| {
            inspect_reviewed_tab_popup(binding, branches, sources)
        })
    }
}

fn inspect<T>(
    verified: &VerifiedSourceClosureInput,
    katana_root: &Path,
    capture: impl FnOnce(
        &CanonicalLeafBindingEvidence,
        &BranchCatalogArtifact,
        &ActionOriginsArtifact,
        &[ValidatedScopeSourceBytes<'_>],
        &SourceClosureArtifact,
    ) -> Result<T, String>,
) -> Result<T, String> {
    let context = semantic::ValidationContext::new()?;
    let prepared =
        preparation::prepare(verified, katana_root, EvidenceCapture::FixedGit, &context)?;
    prepared.validate_memberships(&context)?;
    let binding = &prepared.leaf.canonical_binding;
    let source_bytes = prepared.source.publication_bytes()?;
    let sources = binding.branch_scopes.validated_source_bytes(
        &prepared.source,
        &source_bytes,
        &prepared.branches,
    )?;
    capture(
        binding,
        &prepared.branches,
        &prepared.actions,
        &sources,
        &prepared.source,
    )
}
