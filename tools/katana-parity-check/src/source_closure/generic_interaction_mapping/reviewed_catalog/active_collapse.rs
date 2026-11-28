use super::super::{
    DeclaredEffectKind, GenericInteractionMapping, GenericInteractionMappingEntry, fixed_source,
    reviewed_search::semantic_evidence, validation,
};
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, LeafStatusRecord},
    canonical_leaf_binding::CanonicalLeafBindingEvidence,
    requirement_diagnostic::collapse_relation,
    structured_leaf_candidates::StructuredLeafCandidate,
};

const HEADER: &str = "crates/katana-ui/src/views/top_bar/tab_bar/group_header.rs";
const HEADER_SHA: &str = "sha256:baaf648d4be2b4649af419df9c55ee4b6115ed9247176a65e12310bf0820af70";
const DISPATCH: &str = "crates/katana-ui/src/app/action/dispatch_tertiary.rs";
const DISPATCH_SHA: &str =
    "sha256:115375ae436daeb437d16e6847c70c5b229284a5c1f6f684c36e6c744573d2ea";
const HANDLER: &str = "crates/katana-ui/src/app/action/process_group_lifecycle.rs";
const HANDLER_SHA: &str = "sha256:03f8fa29c1d02a4aa401258bbdf671517e06646e780e9ec12af20f2afc5ce619";

pub(super) fn review_entry(
    tabs: &mut GenericInteractionMapping,
    evidence: &CanonicalLeafBindingEvidence,
    branches: &BranchCatalogArtifact,
    sources: &[(&str, &str, &str)],
) -> Result<(), String> {
    let reviewed = inspect(evidence, branches, sources)?;
    let mut matches = tabs.mappings.iter_mut().filter(|entry| {
        entry.source_candidate_fingerprint == reviewed.source_candidate_fingerprint
    });
    let original = matches
        .next()
        .ok_or("reviewed tab fragment has no collapse entry")?;
    if matches.next().is_some() {
        return Err("reviewed tab fragment has duplicate collapse entries".into());
    }
    /* WHY: 既存タブ候補を再検証しても、選択集合や件数は変えない。 */
    *original = reviewed;
    Ok(())
}

fn inspect(
    evidence: &CanonicalLeafBindingEvidence,
    branches: &BranchCatalogArtifact,
    sources: &[(&str, &str, &str)],
) -> Result<GenericInteractionMappingEntry, String> {
    /* WHY: 別checkoutを開かず、呼出し側が捕捉した固定経路を解析する。 */
    fixed_source(sources, HEADER, HEADER_SHA)?;
    let dispatch = fixed_source(sources, DISPATCH, DISPATCH_SHA)?;
    let handler = fixed_source(sources, HANDLER, HANDLER_SHA)?;
    let relation =
        collapse_relation::build_from_captured(&evidence.structured, branches, dispatch, handler)?;
    let candidates = validation::candidate_index(evidence)?;
    let (fingerprint, candidate) = candidates
        .into_iter()
        .find(|(fingerprint, _)| relation.matches_candidate(fingerprint))
        .ok_or("reviewed collapse has no source candidate")?;
    let leaf = evidence
        .project_leafs(branches)?
        .into_iter()
        .find(|leaf| leaf.source_candidate_fingerprint == fingerprint)
        .ok_or("reviewed collapse has no projected leaf")?;
    mapping(&leaf, candidate)
}

fn mapping(
    leaf: &LeafStatusRecord,
    candidate: &StructuredLeafCandidate,
) -> Result<GenericInteractionMappingEntry, String> {
    let binding = &candidate.requirement_binding;
    if binding.source_sha256 != HEADER_SHA {
        return Err("reviewed collapse candidate differs from the fixed header".into());
    }
    let entry = GenericInteractionMappingEntry {
        source_candidate_fingerprint: candidate.identity_fingerprint.clone(),
        requirement_origin_span: leaf.requirement_origin.span.clone(),
        source_branch_id: binding.branch_id.clone(),
        action_origin_id: format!("katana:AppAction::{}", candidate.route.action_variant),
        required_profile_ids: leaf.required_profile_ids.clone(),
        interaction: "toolbar_activation".into(),
        visible_path: ["Tabs", "Tab group", "Group header"].map(str::to_owned).into(),
        state_preconditions: vec![
            "An expanded or collapsed group has a visible header".into(),
            "The collapse continuation resolves active selection according to group membership".into(),
        ],
        kuc_component: "EguiTextCommandSurface tab-strip group header".into(),
        kle_public_show_signature:
            "EguiTextCommandSurfaceHostRoot::show(&mut self, ui: &mut egui::Ui)".into(),
        kle_opaque_transit: "The tab-strip lease forwards an opaque group proposal; the workspace owner queues the toggle and applies and saves it on the next update".into(),
        declared_effect_kind: DeclaredEffectKind::InProcessHost,
        semantic_evidence: vec![semantic_evidence(binding)],
    };
    validation::validate_identity(leaf, &entry, candidate)?;
    validation::validate_semantics(&entry)?;
    Ok(entry)
}

#[cfg(test)]
#[path = "active_collapse_tests.rs"]
mod tests;
