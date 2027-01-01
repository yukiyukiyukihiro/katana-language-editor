use super::super::{
    DeclaredEffectKind, GenericInteractionMapping, GenericInteractionMappingEntry, fixed_source,
    reviewed_search::semantic_evidence, validation,
};
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, LeafStatusRecord},
    canonical_leaf_binding::CanonicalLeafBindingEvidence,
    structured_leaf_candidates::StructuredLeafCandidate,
};

const REQUIREMENT: &str = "scroll.search-and-jump";
const ACTION: &str = "SelectDocumentAndJump";
const HANDLER: &str = "crates/katana-ui/src/app/action/process_document.rs";
const HANDLER_SHA: &str = "sha256:db321433bc6083cf1040223c88fccf2d9b0460e1b522189ca3418bf5266ea408";

struct JumpOutcome {
    fingerprint: &'static str,
    state: &'static str,
    effect: &'static str,
}

const OUTCOMES: &[JumpOutcome] = &[
    JumpOutcome {
        fingerprint: "sha256:d606de00387646210feed088479519f9a526f9f590dcd6e4bd81d59b15a8757b",
        state: "Workspace search modal is open",
        effect: "closes the workspace search modal and sets the logical row target",
    },
    JumpOutcome {
        fingerprint: "sha256:77431c2e802bd84566b7814d649c7a8d713f13f49d7ae2a6e650ffc643ebe125",
        state: "The selected document is in PreviewOnly mode",
        effect: "switches the selected document to CodeOnly and sets the logical row target",
    },
];

pub(super) fn inspect(
    evidence: &CanonicalLeafBindingEvidence,
    branches: &BranchCatalogArtifact,
    sources: &[(&str, &str, &str)],
) -> Result<GenericInteractionMapping, String> {
    fixed_source(sources, HANDLER, HANDLER_SHA)?;
    let candidates = validation::candidate_index(evidence)?;
    let leaves = evidence.project_leafs(branches)?;
    let mappings = OUTCOMES
        .iter()
        .map(|outcome| {
            let candidate = candidates
                .get(outcome.fingerprint)
                .ok_or("reviewed Markdown result jump has no source candidate")?;
            let leaf = leaves
                .iter()
                .find(|leaf| leaf.source_candidate_fingerprint == outcome.fingerprint)
                .ok_or("reviewed Markdown result jump has no projected leaf")?;
            outcome.mapping(leaf, candidate)
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(GenericInteractionMapping {
        schema: validation::SCHEMA.into(),
        mappings,
    })
}

impl JumpOutcome {
    fn mapping(
        &self,
        leaf: &LeafStatusRecord,
        candidate: &StructuredLeafCandidate,
    ) -> Result<GenericInteractionMappingEntry, String> {
        verify_handler(candidate)?;
        let binding = &candidate.requirement_binding;
        let entry = GenericInteractionMappingEntry {
            source_candidate_fingerprint: self.fingerprint.into(),
            requirement_origin_span: leaf.requirement_origin.span.clone(),
            source_branch_id: binding.branch_id.clone(),
            action_origin_id: format!("katana:AppAction::{ACTION}"),
            required_profile_ids: leaf.required_profile_ids.clone(),
            interaction: "search".into(),
            visible_path: ["Workspace search", "Markdown content", "Select result"]
                .map(str::to_owned)
                .into(),
            state_preconditions: vec![
                "A current Markdown result resolves to a document and a logical line".into(),
                self.state.into(),
            ],
            kuc_component: "EguiTextCommandSurface host root selection dialog (SelectionDialogProjectionLease)".into(),
            kle_public_show_signature: "EguiTextCommandSurfaceEditor::show_with_closed_frame<Forwarder>(&mut self, ui: &mut egui::Ui, forwarder: &mut Forwarder)".into(),
            kle_opaque_transit: format!("KucRootEventBatchForwarder transfers the opaque result; WorkspaceSearchDialog resolves it and the workspace owner {}", self.effect),
            declared_effect_kind: DeclaredEffectKind::InProcessHost,
            semantic_evidence: vec![semantic_evidence(binding)],
        };
        validation::validate_identity(leaf, &entry, candidate)?;
        validation::validate_semantics(&entry)?;
        Ok(entry)
    }
}

fn verify_handler(candidate: &StructuredLeafCandidate) -> Result<(), String> {
    let binding = &candidate.requirement_binding;
    if binding.requirement_id != REQUIREMENT
        || binding.source_path != HANDLER
        || binding.source_sha256 != HANDLER_SHA
        || candidate.route.action_variant != ACTION
    {
        return Err("reviewed Markdown result jump has a different handler route".into());
    }
    Ok(())
}
