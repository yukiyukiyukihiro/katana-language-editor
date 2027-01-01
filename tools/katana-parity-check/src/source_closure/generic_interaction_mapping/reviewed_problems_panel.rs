use serde::Serialize;

use super::source_range::{SourceRange, Span, ranges};

#[path = "reviewed_problem_scope_transitions.rs"]
mod scope_transitions;

const PANEL: &str = "crates/katana-ui/src/views/panels/problems/ui.rs";
const PANEL_SHA: &str = "sha256:da28c11efb73b980bc6811084cfeef9795e37d1c0e7899d3cb8bc340fdca40c2";
const SCOPE: &str = "crates/katana-ui/src/views/panels/problems/scope.rs";
const SCOPE_SHA: &str = "sha256:bc138b52ebc38d50ffd14bc4bb9e390ca110732bdad92862c6fcb5a052428d93";
const STATE: &str = "crates/katana-ui/src/app_state.rs";
const STATE_SHA: &str = "sha256:73e4ac553005116cd83b8f68577c8afd285a9cbf62bc3271f38a471826784541";

const REQUIREMENTS: &[&str] = &[
    "diagnostic.problems-panel-toggle",
    "diagnostic.problems-panel-close",
    "diagnostic.problems-scope-open-tabs",
    "diagnostic.problems-scope-active-tab",
];

const SOURCES: &[(&str, &str, &[Span])] = &[
    (
        "crates/katana-ui/src/views/app_frame/ui.rs",
        "sha256:1be493e979d2910485bcbd27aedec6949f451500a1be8b81100555adfe9a8be1",
        &[
            ("status_count_and_pending_action", 33, 47),
            ("status_control_projection", 65, 75),
        ],
    ),
    (
        "crates/katana-ui/src/views/top_bar/status_bar.rs",
        "sha256:0d6b6328533cd82a41b9370b2b407dd063ad78d3b6a48e82177f1c3472ba2496",
        &[("problem_count_click", 72, 91)],
    ),
    (
        "crates/katana-ui/src/shell_ui/shell_ui_update.rs",
        "sha256:3700bc4babe41aaa8e7dc3d1caaefef9761d31e2ead05ec8e7ad52cff71bab80",
        &[("pending_action_processing", 69, 83)],
    ),
    (
        "crates/katana-ui/src/app/action/mod.rs",
        "sha256:e69516184484471a5e3fe8c86c3b56e579d48bb8ec0513ea4b39b56172f8dc2a",
        &[("action_processing_dispatch", 97, 99)],
    ),
    (
        "crates/katana-ui/src/app/action/dispatch.rs",
        "sha256:24f0a03a6ba9b83b0fd03b0c1b2f7bd5ef5e652c0e4fbe12ac09a0438dc1c5fc",
        &[("secondary_action_forwarding", 116, 116)],
    ),
    (
        "crates/katana-ui/src/app/action/dispatch_secondary.rs",
        "sha256:ec1e95d3233b8f5454c408dc59b533d214923ed58f1e85abb2abcdf7a80ce315",
        &[("problem_panel_toggle", 105, 105)],
    ),
    (
        PANEL,
        PANEL_SHA,
        &[
            ("open_panel_rendering", 18, 28),
            ("scope_control_rendering", 61, 68),
            ("close_control", 72, 82),
        ],
    ),
    (
        SCOPE,
        SCOPE_SHA,
        &[
            ("scope_control_change", 12, 31),
            ("scope_resolution", 34, 55),
        ],
    ),
    (
        STATE,
        STATE_SHA,
        &[("scope_path_membership_and_count", 110, 132)],
    ),
    (
        "crates/katana-ui/src/state/diagnostics.rs",
        "sha256:44fd19eb73ccf2bcf9f25dfc0ff608051cd7c7f0479119f746868ced025af0bb",
        &[("count_official_diagnostics_for_selected_paths", 105, 116)],
    ),
];

#[derive(Serialize)]
pub(super) struct ProblemsPanelSource {
    requirement_ids: &'static [&'static str],
    source_ranges: Vec<SourceRange>,
    direct_scope_transitions: Vec<scope_transitions::ScopeTransition>,
    runtime_verified: bool,
}

pub(super) fn inspect(sources: &[(&str, &str, &str)]) -> Result<ProblemsPanelSource, String> {
    let mut source_ranges = Vec::new();
    for &(path, sha, spans) in SOURCES {
        source_ranges.extend(ranges(sources, path, sha, spans)?);
    }
    Ok(ProblemsPanelSource {
        requirement_ids: REQUIREMENTS,
        source_ranges,
        direct_scope_transitions: scope_transitions::inspect(sources)?,
        runtime_verified: false,
    })
}
