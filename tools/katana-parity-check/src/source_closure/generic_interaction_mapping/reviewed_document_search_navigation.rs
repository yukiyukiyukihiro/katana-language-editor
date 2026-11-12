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
const SOURCES: &[(&str, &str)] = &[
    (
        "crates/katana-ui/src/views/top_bar/search.rs",
        "sha256:ce3cbd6e5fd90eb1f8e0d90dc7b6f407e2608f28c7c1194f4d9b77a2a8f1ba5b",
    ),
    (
        "crates/katana-ui/src/app/action/dispatch_secondary.rs",
        "sha256:ec1e95d3233b8f5454c408dc59b533d214923ed58f1e85abb2abcdf7a80ce315",
    ),
    (
        "crates/katana-ui/src/app/action/process_helpers.rs",
        "sha256:c513d283fdeadd98aac4e32fc0897b17352168c5e412c051472f28ff37b64e4b",
    ),
    (
        "crates/katana-ui/src/app/doc_search.rs",
        "sha256:729b2d0d1bf060f0faf0533712a554fc7d393e3edf19f7989fcda4b467a6155c",
    ),
];

struct PointerRoute {
    candidate: &'static str,
    action: &'static str,
    control: &'static str,
}

const POINTER_ROUTES: &[PointerRoute] = &[
    PointerRoute {
        candidate: "sha256:8c44351febb2adbca4283ca2057f61174800f1abcd836d0d18ee71605febca25",
        action: "DocSearchNext",
        control: "Next match",
    },
    PointerRoute {
        candidate: "sha256:87b68489503983c1b18904feb8620afbafaad0c82afa314ce3dc19a45e7bfda5",
        action: "DocSearchPrev",
        control: "Previous match",
    },
];

pub(super) fn inspect(
    evidence: &CanonicalLeafBindingEvidence,
    branches: &BranchCatalogArtifact,
    sources: &[(&str, &str, &str)],
) -> Result<GenericInteractionMapping, String> {
    for &(path, hash) in SOURCES {
        fixed_source(sources, path, hash)?;
    }
    let candidates = validation::candidate_index(evidence)?;
    let leaves = evidence.project_leafs(branches)?;
    let mut mappings = Vec::with_capacity(POINTER_ROUTES.len());
    for route in POINTER_ROUTES {
        let candidate = candidates
            .get(route.candidate)
            .ok_or("reviewed document search control has no source candidate")?;
        let leaf = leaves
            .iter()
            .find(|leaf| leaf.source_candidate_fingerprint == route.candidate)
            .ok_or("reviewed document search control has no projected leaf")?;
        mappings.push(route.mapping(leaf, candidate)?);
    }
    Ok(GenericInteractionMapping {
        schema: validation::SCHEMA.into(),
        mappings,
    })
}

impl PointerRoute {
    fn mapping(
        &self,
        leaf: &LeafStatusRecord,
        candidate: &StructuredLeafCandidate,
    ) -> Result<GenericInteractionMappingEntry, String> {
        let binding = &candidate.requirement_binding;
        if binding.requirement_id != REQUIREMENT || candidate.route.action_variant != self.action {
            return Err("reviewed document search control has a different source action".into());
        }
        let entry = GenericInteractionMappingEntry {
            source_candidate_fingerprint: self.candidate.into(),
            requirement_origin_span: leaf.requirement_origin.span.clone(),
            source_branch_id: binding.branch_id.clone(),
            action_origin_id: format!("katana:AppAction::{}", self.action),
            required_profile_ids: leaf.required_profile_ids.clone(),
            interaction: "search".into(),
            visible_path: ["Document search", self.control].map(str::to_owned).into(),
            state_preconditions: vec![
                "Document search is visible for the active text document".into(),
                "The current query has a match and the search control is enabled".into(),
            ],
            kuc_component: "SearchControlStrip in the retained editor root".into(),
            kle_public_show_signature: "EguiTextCommandSurfaceEditor::show_with_closed_frame<Forwarder>(&mut self, ui: &mut egui::Ui, forwarder: &mut Forwarder)".into(),
            kle_opaque_transit: "KucRootEventBatchForwarder transfers the navigation event; the document owner advances the match and issues one logical row scroll request".into(),
            declared_effect_kind: DeclaredEffectKind::InProcessHost,
            semantic_evidence: vec![semantic_evidence(binding)],
        };
        validation::validate_identity(leaf, &entry, candidate)?;
        validation::validate_semantics(&entry)?;
        Ok(entry)
    }
}
