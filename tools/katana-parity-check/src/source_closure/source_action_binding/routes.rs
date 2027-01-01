use super::super::requirement_binding::RequirementBindingResult;
use super::facts::binding_id;
use super::requirement_route::matches_indexed;
use super::types::{
    BRANCH_SPAN_PRECISION, IndexedConstruction, IndexedDefinition, IndexedDispatch,
    SourceActionRouteCandidate, SourceActionUnresolved,
};

#[derive(Default)]
pub(super) struct ConstructionRoutes {
    pub(super) candidates: Vec<SourceActionRouteCandidate>,
    pub(super) unresolved: Vec<SourceActionUnresolved>,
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
        .filter(|binding| matches_indexed(construction, dispatch, binding))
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
