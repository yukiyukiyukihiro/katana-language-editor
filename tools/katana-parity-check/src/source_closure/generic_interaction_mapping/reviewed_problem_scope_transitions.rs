use serde::Serialize;

use super::super::source_range::{SourceRange, Span, ranges};

use super::{PANEL, PANEL_SHA, SCOPE, SCOPE_SHA, STATE, STATE_SHA};

const PANEL_SCOPE: &[Span] = &[("render_scope_control", 67, 67)];

const COMMON: &[Span] = &[
    ("scope_choices_and_current_selection", 12, 17),
    ("scope_control_input_and_changed_guard", 19, 31),
    ("visible_scope_lookup", 34, 36),
];

#[derive(Serialize)]
pub(super) struct ScopeTransition {
    requirement_id: &'static str,
    tested_scope_key: &'static str,
    native_scope: &'static str,
    retained_event: &'static str,
    source_ranges: Vec<SourceRange>,
}

struct ScopeRoute {
    requirement: &'static str,
    key: &'static str,
    scope: &'static str,
    selector: Span,
    documents: Span,
}

const ROUTES: &[ScopeRoute] = &[
    ScopeRoute {
        requirement: "diagnostic.problems-scope-open-tabs",
        key: "open",
        scope: "ProblemsScope::OpenTabs",
        selector: ("select_open_tabs", 52, 54),
        documents: ("open_document_paths", 112, 117),
    },
    ScopeRoute {
        requirement: "diagnostic.problems-scope-active-tab",
        key: "active",
        scope: "ProblemsScope::ActiveTab",
        selector: ("select_active_tab", 49, 51),
        documents: ("active_document_path_or_empty", 118, 121),
    },
];

pub(super) fn inspect(sources: &[(&str, &str, &str)]) -> Result<Vec<ScopeTransition>, String> {
    ROUTES
        .iter()
        .map(|route| transition(route, sources))
        .collect()
}

fn transition(
    route: &ScopeRoute,
    sources: &[(&str, &str, &str)],
) -> Result<ScopeTransition, String> {
    let mut source_ranges = ranges(sources, PANEL, PANEL_SHA, PANEL_SCOPE)?;
    source_ranges.extend(ranges(sources, SCOPE, SCOPE_SHA, COMMON)?);
    source_ranges.extend(ranges(sources, SCOPE, SCOPE_SHA, &[route.selector])?);
    source_ranges.extend(ranges(sources, STATE, STATE_SHA, &[route.documents])?);
    Ok(ScopeTransition {
        requirement_id: route.requirement,
        tested_scope_key: route.key,
        native_scope: route.scope,
        retained_event: "DiagnosticsListEvent::ScopeSelected",
        source_ranges,
    })
}
