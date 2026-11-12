mod build;
mod facts;
mod handler_route;
mod order;
mod requirement_route;
mod reviewed_adjacent_actions;
mod reviewed_diagnostic_actions;
mod reviewed_doc_search_navigation;
mod reviewed_doc_search_toggle;
mod reviewed_document_update;
mod reviewed_editor_input;
mod reviewed_frame_navigation;
mod reviewed_inline;
mod reviewed_layout;
mod reviewed_panel_toggle;
mod reviewed_scroll_jump;
mod reviewed_theme_refresh;
mod reviewed_view_commands;
mod reviewed_view_controls;
mod reviewed_workspace_search;
mod routes;
mod span;
mod types;

pub(crate) use types::{
    SourceActionBindingReport, SourceActionFact, SourceActionRouteCandidate, SourceActionUnresolved,
};

impl SourceActionFact {
    pub(super) fn matches_line_range(
        &self,
        path: &str,
        start_line: usize,
        end_line: usize,
    ) -> bool {
        self.path == path
            && span::parse_span(&self.span).is_ok_and(|span| {
                span.file == path && span.start_line == start_line && span.end_line == end_line
            })
    }
}

impl SourceActionBindingReport {
    pub(crate) fn binding_id(binding: &super::requirement_binding::RequirementBinding) -> String {
        facts::binding_id(binding)
    }

    pub(crate) fn validate_fact_span(fact: &SourceActionFact) -> Result<(), String> {
        facts::validate_fact_span(fact)
    }

    pub(crate) fn route_matches_binding(
        route: &SourceActionRouteCandidate,
        binding: &super::requirement_binding::RequirementBinding,
    ) -> Result<bool, String> {
        requirement_route::matches_route(route, binding)
    }
}

#[cfg(test)]
#[path = "../source_action_binding_tests/mod.rs"]
pub(in crate::source_closure) mod tests;
