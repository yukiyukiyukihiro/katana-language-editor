use std::collections::BTreeMap;

use serde::Serialize;

use super::{
    DeclaredEffectKind, GenericInteractionMapping, GenericInteractionMappingEntry,
    SemanticEvidence, validation,
};
use crate::source_closure::{
    artifact_model::{ActionOriginsArtifact, BranchCatalogArtifact, LeafStatusRecord},
    canonical_leaf_binding::CanonicalLeafBindingEvidence,
    requirement_binding::RequirementBindingResult,
    requirement_reference_catalog::semantic_membership::canonical::{
        ReviewedSearchRoute, reviewed_search_links,
    },
    source_action_binding::SourceActionFact,
    structured_leaf_candidates::StructuredLeafCandidate,
};

#[derive(Serialize)]
pub(in crate::source_closure) struct ReviewedSearchMapping {
    schema: &'static str,
    diagnostic_only: bool,
    execution_performed: bool,
    passing_claimed: bool,
    total_source_candidates: usize,
    remaining_unmapped_candidates: usize,
    pub(super) mapping_fragment: GenericInteractionMapping,
}

pub(in crate::source_closure) fn inspect_reviewed_search(
    evidence: &CanonicalLeafBindingEvidence,
    branches: &BranchCatalogArtifact,
    actions: &ActionOriginsArtifact,
    sources: &[(&str, &str, &str)],
) -> Result<ReviewedSearchMapping, String> {
    RequirementBindingResult::ensure_same_root(&branches.root, &actions.root)?;
    let routes = reviewed_search_links(&evidence.semantic_memberships, sources)?;
    if routes.len() != 2 {
        return Err("expected both reviewed search action routes".into());
    }
    let projected = evidence.project_leafs(branches)?;
    let leafs = projected
        .iter()
        .map(|leaf| (leaf.source_candidate_fingerprint.as_str(), leaf))
        .collect::<BTreeMap<_, _>>();
    let mut mappings = Vec::new();
    for route in &routes {
        verify_action_origin(actions, route)?;
        for branch in &route.branch_ids {
            let candidate = exact_candidate(&evidence.structured.candidates, route, branch)?;
            let leaf = leafs
                .get(candidate.identity_fingerprint.as_str())
                .ok_or("reviewed search candidate has no projected leaf")?;
            mappings.push(mapping_entry(leaf, candidate, route)?);
        }
    }
    inspection(mappings, leafs.len())
}

fn inspection(
    mappings: Vec<GenericInteractionMappingEntry>,
    total: usize,
) -> Result<ReviewedSearchMapping, String> {
    let mapping_fragment = GenericInteractionMapping {
        schema: validation::SCHEMA.into(),
        mappings,
    };
    let count = validation::index_entries(&mapping_fragment)?.len();
    let remaining = total
        .checked_sub(count)
        .ok_or("search fragment exceeds source candidate count")?;
    Ok(ReviewedSearchMapping {
        schema: "kle.reviewed-search-mapping-inspection.v1",
        diagnostic_only: true,
        execution_performed: false,
        passing_claimed: false,
        total_source_candidates: total,
        remaining_unmapped_candidates: remaining,
        mapping_fragment,
    })
}

fn verify_action_origin(
    actions: &ActionOriginsArtifact,
    route: &ReviewedSearchRoute,
) -> Result<(), String> {
    let action = format!("AppAction::{}", route.action);
    let mut matches = actions
        .actions
        .iter()
        .filter(|origin| origin.action_id == action);
    let found = matches
        .next()
        .ok_or_else(|| format!("canonical search action origin absent: {action}"))?;
    let variant = format!("variant_span={}", route.definition.span);
    let site = format!("span={}", route.construction.span);
    if matches.next().is_some()
        || !found
            .definition_span
            .split(';')
            .any(|value| value == variant)
        || !found
            .construction_sites
            .iter()
            .any(|value| value.split(';').any(|field| field == site))
    {
        return Err(format!("canonical search action origin differs: {action}"));
    }
    Ok(())
}

fn exact_candidate<'a>(
    candidates: &'a [StructuredLeafCandidate],
    route: &ReviewedSearchRoute,
    branch: &str,
) -> Result<&'a StructuredLeafCandidate, String> {
    let mut matching = candidates.iter().filter(|candidate| {
        let binding = &candidate.requirement_binding;
        binding.requirement_id == route.requirement_id
            && binding.branch_id == branch
            && candidate.route.action_variant == route.action
    });
    let found = matching.next().ok_or_else(|| {
        format!(
            "reviewed search candidate absent: {} / {branch}",
            route.requirement_id
        )
    })?;
    if matching.next().is_some()
        || !same_fact(&found.route.definition, &route.definition)
        || !same_fact(&found.route.construction, &route.construction)
        || !same_fact(&found.route.dispatch, &route.dispatch)
    {
        return Err(format!(
            "reviewed search candidate differs: {} / {branch}",
            route.requirement_id
        ));
    }
    Ok(found)
}

fn same_fact(left: &SourceActionFact, right: &SourceActionFact) -> bool {
    left.path == right.path && left.sha256 == right.sha256 && left.span == right.span
}

fn mapping_entry(
    leaf: &LeafStatusRecord,
    candidate: &StructuredLeafCandidate,
    route: &ReviewedSearchRoute,
) -> Result<GenericInteractionMappingEntry, String> {
    let binding = &candidate.requirement_binding;
    let (mode, host_effect) = search_effect(&route.action)?;
    let entry = GenericInteractionMappingEntry {
        source_candidate_fingerprint: leaf.source_candidate_fingerprint.clone(),
        requirement_origin_span: leaf.requirement_origin.span.clone(),
        source_branch_id: binding.branch_id.clone(),
        action_origin_id: format!("katana:AppAction::{}", route.action),
        required_profile_ids: leaf.required_profile_ids.clone(),
        interaction: "search".into(),
        visible_path: vec!["Workspace search".into(), mode.into(), "Select result".into()],
        state_preconditions: vec!["Workspace search dialog open".into(), "A current result with a resolvable document target exists".into()],
        kuc_component: "EguiTextCommandSurface host root selection dialog (SelectionDialogProjectionLease)".into(),
        kle_public_show_signature: "EguiTextCommandSurfaceEditor::show_with_closed_frame<Forwarder>(&mut self, ui: &mut egui::Ui, forwarder: &mut Forwarder)".into(),
        kle_opaque_transit: format!("KucRootEventBatchForwarder transfers the opaque result once; WorkspaceSearchDialog resolves it and {host_effect}"),
        declared_effect_kind: DeclaredEffectKind::InProcessHost,
        semantic_evidence: vec![semantic_evidence(binding)],
    };
    validation::validate_identity(leaf, &entry, candidate)?;
    validation::validate_semantics(&entry)?;
    Ok(entry)
}

pub(super) fn semantic_evidence(
    binding: &crate::source_closure::requirement_binding::RequirementBinding,
) -> SemanticEvidence {
    SemanticEvidence {
        source_path: binding.source_path.clone(),
        source_sha256: binding.source_sha256.clone(),
        branch_id: binding.branch_id.clone(),
        span_start_line: binding.span_start_line,
        span_end_line: binding.span_end_line,
        source_excerpt_sha256: binding.source_excerpt_sha256.clone(),
    }
}

fn search_effect(action: &str) -> Result<(&'static str, &'static str), String> {
    match action {
        "SelectDocument" => Ok((
            "Filename results",
            "the workspace owner selects the document",
        )),
        "SelectDocumentAndJump" => Ok((
            "Markdown results",
            "the workspace owner selects the document and jumps to the source line",
        )),
        _ => Err(format!("unreviewed search host effect: {action}")),
    }
}
