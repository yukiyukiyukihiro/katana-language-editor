use super::super::requirement_binding::RequirementBinding;
use super::span::parse_span;
use super::types::{
    IndexedConstruction, IndexedDispatch, ParsedSpan, SourceActionFact, SourceActionRouteCandidate,
};
use super::{
    reviewed_adjacent_actions, reviewed_diagnostic_actions, reviewed_doc_search_navigation,
    reviewed_doc_search_toggle, reviewed_document_update, reviewed_editor_input,
    reviewed_frame_navigation, reviewed_panel_toggle, reviewed_scroll_jump, reviewed_theme_refresh,
    reviewed_view_commands, reviewed_view_controls, reviewed_workspace_search,
};

pub(super) fn matches_route(
    route: &SourceActionRouteCandidate,
    binding: &RequirementBinding,
) -> Result<bool, String> {
    let span = parse_span(&route.construction.span)?;
    Ok(matches_binding(
        &route.action_variant,
        &route.construction,
        &span,
        &route.dispatch,
        binding,
    ))
}

pub(super) fn matches_indexed(
    construction: &IndexedConstruction,
    dispatch: &IndexedDispatch,
    binding: &RequirementBinding,
) -> bool {
    matches_binding(
        &construction.variant,
        &construction.fact,
        &construction.span,
        &dispatch.fact,
        binding,
    )
}

fn matches_binding(
    action: &str,
    construction: &SourceActionFact,
    span: &ParsedSpan,
    dispatch: &SourceActionFact,
    binding: &RequirementBinding,
) -> bool {
    let direct = span.file == binding.source_path
        && span.start_line >= binding.span_start_line
        && span.end_line <= binding.span_end_line
        && accepts_direct_requirement(action, construction, &binding.requirement_id);
    direct
        || reviewed_document_update::accepts_handler(action, construction, dispatch, binding)
        || reviewed_scroll_jump::accepts_handler(action, construction, dispatch, binding)
        || reviewed_doc_search_navigation::accepts_handler(action, construction, dispatch, binding)
        || reviewed_view_commands::accepts_handler(action, construction, dispatch, binding)
}

fn accepts_direct_requirement(action: &str, fact: &SourceActionFact, requirement: &str) -> bool {
    reviewed_adjacent_actions::accepts_requirement(action, fact, requirement)
        && reviewed_panel_toggle::accepts_requirement(action, fact, requirement)
        && reviewed_diagnostic_actions::accepts_requirement(action, fact, requirement)
        && reviewed_doc_search_navigation::accepts_requirement(action, fact, requirement)
        && reviewed_doc_search_toggle::accepts_requirement(action, fact, requirement)
        && reviewed_document_update::accepts_requirement(action, fact, requirement)
        && reviewed_editor_input::accepts_requirement(action, fact, requirement)
        && reviewed_frame_navigation::accepts_requirement(action, fact, requirement)
        && reviewed_theme_refresh::accepts_requirement(action, fact, requirement)
        && reviewed_view_controls::accepts_requirement(action, fact, requirement)
        && reviewed_workspace_search::accepts_requirement(action, fact, requirement)
}
