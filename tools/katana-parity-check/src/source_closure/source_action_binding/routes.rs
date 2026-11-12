use super::super::requirement_binding::RequirementBinding;
use super::super::requirement_binding::RequirementBindingResult;
use super::facts::{binding_id, construction_is_within_branch};
use super::reviewed_diagnostic_actions;
use super::reviewed_doc_search_toggle;
use super::reviewed_editor_input;
use super::reviewed_frame_navigation;
use super::reviewed_panel_toggle;
use super::reviewed_theme_refresh;
use super::reviewed_view_controls;
use super::reviewed_workspace_search;
use super::span::parse_span;
use super::types::{
    BRANCH_SPAN_PRECISION, IndexedConstruction, IndexedDefinition, IndexedDispatch,
    SourceActionFact, SourceActionRouteCandidate, SourceActionUnresolved,
};

#[derive(Default)]
pub(super) struct ConstructionRoutes {
    pub(super) candidates: Vec<SourceActionRouteCandidate>,
    pub(super) unresolved: Vec<SourceActionUnresolved>,
}

pub(super) fn route_construction_is_within_binding(
    route: &SourceActionRouteCandidate,
    binding: &RequirementBinding,
) -> Result<bool, String> {
    let construction = parse_span(&route.construction.span)?;
    Ok(construction.file == binding.source_path
        && construction.start_line >= binding.span_start_line
        && construction.end_line <= binding.span_end_line
        && accepts_reviewed_requirement(
            &route.action_variant,
            &route.construction,
            &binding.requirement_id,
        ))
}

fn accepts_reviewed_requirement(action: &str, fact: &SourceActionFact, requirement: &str) -> bool {
    reviewed_panel_toggle::accepts_requirement(action, fact, requirement)
        && reviewed_diagnostic_actions::accepts_requirement(action, fact, requirement)
        && reviewed_doc_search_toggle::accepts_requirement(action, fact, requirement)
        && reviewed_editor_input::accepts_requirement(action, fact, requirement)
        && reviewed_frame_navigation::accepts_requirement(action, fact, requirement)
        && reviewed_theme_refresh::accepts_requirement(action, fact, requirement)
        && reviewed_view_controls::accepts_requirement(action, fact, requirement)
        && reviewed_workspace_search::accepts_requirement(action, fact, requirement)
}

impl ConstructionRoutes {
    pub(super) fn build(
        construction: &IndexedConstruction,
        definition: Option<&Result<IndexedDefinition, String>>,
        dispatches: &[IndexedDispatch],
        requirements: &RequirementBindingResult,
    ) -> Self {
        let definition = match indexed_definition(construction, definition) {
            Ok(definition) => definition,
            Err(result) => return result,
        };
        let matching = matching_dispatches(construction, dispatches);
        if matching.is_empty() {
            return Self::unresolved(
                construction,
                "missing_dispatch_arm",
                "construction has no explicit dispatch arm for its AppAction variant",
            );
        }
        let mut result = Self::default();
        for dispatch in matching {
            append_dispatch_route(
                &mut result,
                construction,
                definition,
                dispatch,
                requirements,
            );
        }
        result
    }

    fn unresolved(construction: &IndexedConstruction, kind: &str, reason: &str) -> Self {
        Self {
            candidates: Vec::new(),
            unresolved: vec![SourceActionUnresolved {
                kind: kind.into(),
                source_edge_kind: None,
                source_edge_detail: None,
                source_edge_resolution: None,
                action_variant: Some(construction.variant.clone()),
                path: construction.path.clone(),
                span: Some(construction.fact.span.clone()),
                reason: reason.into(),
            }],
        }
    }
}

fn indexed_definition<'a>(
    construction: &IndexedConstruction,
    definition: Option<&'a Result<IndexedDefinition, String>>,
) -> Result<&'a IndexedDefinition, ConstructionRoutes> {
    match definition {
        Some(Ok(definition)) => Ok(definition),
        Some(Err(reason)) => Err(ConstructionRoutes::unresolved(
            construction,
            "ambiguous_definition",
            reason,
        )),
        None => Err(ConstructionRoutes::unresolved(
            construction,
            "missing_definition",
            "construction has no indexed AppAction definition",
        )),
    }
}

fn matching_dispatches<'a>(
    construction: &IndexedConstruction,
    dispatches: &'a [IndexedDispatch],
) -> Vec<&'a IndexedDispatch> {
    dispatches
        .iter()
        .filter(|dispatch| dispatch.action_variant == construction.variant)
        .collect()
}

fn append_dispatch_route(
    result: &mut ConstructionRoutes,
    construction: &IndexedConstruction,
    definition: &IndexedDefinition,
    dispatch: &IndexedDispatch,
    requirements: &RequirementBindingResult,
) {
    if append_dispatch_unresolved(result, construction, dispatch) {
        return;
    }
    let requirement_binding_ids = requirements
        .bindings
        .iter()
        .filter(|binding| {
            binding.source_path == construction.path
                && construction_is_within_branch(construction, binding)
                && accepts_reviewed_requirement(
                    &construction.variant,
                    &construction.fact,
                    &binding.requirement_id,
                )
        })
        .map(binding_id)
        .collect();
    result.candidates.push(SourceActionRouteCandidate {
        action_variant: construction.variant.clone(),
        definition: definition.fact.clone(),
        construction: construction.fact.clone(),
        dispatch: dispatch.fact.clone(),
        dispatch_variant_pattern: dispatch.variant_pattern.clone(),
        requirement_binding_ids,
        branch_span_precision: BRANCH_SPAN_PRECISION.into(),
    });
}

fn append_dispatch_unresolved(
    result: &mut ConstructionRoutes,
    construction: &IndexedConstruction,
    dispatch: &IndexedDispatch,
) -> bool {
    if dispatch.unresolved_reasons.is_empty() {
        return false;
    }
    result
        .unresolved
        .extend(
            dispatch
                .unresolved_reasons
                .iter()
                .map(|reason| SourceActionUnresolved {
                    kind: "unresolved_dispatch_arm".into(),
                    source_edge_kind: None,
                    source_edge_detail: None,
                    source_edge_resolution: None,
                    action_variant: Some(construction.variant.clone()),
                    path: dispatch.path.clone(),
                    span: Some(dispatch.span.clone()),
                    reason: reason.clone(),
                }),
        );
    true
}
