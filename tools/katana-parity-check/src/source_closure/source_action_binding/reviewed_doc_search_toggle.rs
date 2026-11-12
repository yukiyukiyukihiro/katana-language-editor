use std::collections::BTreeMap;

use super::super::scan_state::DispatchArm;
use super::types::SourceActionFact;

const DISPATCH: &str = "crates/katana-ui/src/app/action/dispatch_secondary.rs";
const DISPATCH_SHA: &str =
    "sha256:ec1e95d3233b8f5454c408dc59b533d214923ed58f1e85abb2abcdf7a80ce315";
const TOGGLE_ARM: &str =
    "katana:crates/katana-ui/src/app/action/dispatch_secondary.rs:89:12-101:13";
const QUERY_RELAY: &str =
    "katana:crates/katana-ui/src/app/action/dispatch_secondary.rs:96:40-96:72";
const PINS: &[(&str, &str)] = &[
    (DISPATCH, DISPATCH_SHA),
    (
        "crates/katana-ui/src/shell/types.rs",
        "sha256:5663098c352d2ddd3ca54870cfb45e6c91caeb6079148672ee0afefff857a095",
    ),
    (
        "crates/katana-ui/src/state/search.rs",
        "sha256:b8a0dbda225ab95280edcddebb28678f45042e3774074988a15c17e1675d4ea7",
    ),
    (
        "crates/katana-ui/src/shell/mod.rs",
        "sha256:be013dc77f791c249336e381e387f64443f9ac3acc119af3c94a9d57babb692a",
    ),
];

const UNCERTAINTIES: &[&str] = &[
    "multiple direct handler calls",
    "nested condition or match prevents final handler resolution",
    "macro, closure, trait, or indirect dispatch remains unresolved",
];

type Call = (
    &'static str,
    &'static str,
    &'static str,
    Option<&'static str>,
);

const CALLS: &[Call] = &[
    ("ctx.memory_mut", "method", "other", Some("memory_mut")),
    ("m.data.insert_temp", "method", "other", Some("insert_temp")),
    ("egui::Id::new", "path", "static", None),
    (
        "self.trigger_action",
        "self_method",
        "self",
        Some("trigger_action"),
    ),
    (
        "self.state.search.doc_search_matches.clear",
        "method",
        "other",
        Some("clear"),
    ),
];

/* WHY: 固定の開閉分岐と再検索の配送先を照合する。実行証跡は個別に検証する。 */
pub(super) fn proves_toggle(arm: &DispatchArm, sources: &BTreeMap<String, String>) -> bool {
    arm.action_variant == "ToggleDocSearch"
        && arm.file == DISPATCH
        && arm.dispatch_symbol == "impl::dispatch_secondary"
        && arm.receiver_type.as_deref() == Some("KatanaApp")
        && arm.arm_span == TOGGLE_ARM
        && arm
            .unresolved_reasons
            .iter()
            .map(String::as_str)
            .eq(UNCERTAINTIES.iter().copied())
        && matches_calls(arm)
        && PINS
            .iter()
            .all(|(path, digest)| sources.get(*path).is_some_and(|found| found == digest))
}

fn matches_calls(arm: &DispatchArm) -> bool {
    arm.handler_calls
        .iter()
        .map(String::as_str)
        .eq(CALLS.iter().map(|call| call.0))
        && arm
            .handler_call_facts
            .iter()
            .map(|fact| {
                (
                    fact.syntax.as_str(),
                    fact.kind.as_str(),
                    fact.receiver_shape.as_str(),
                    fact.method.as_deref(),
                )
            })
            .eq(CALLS.iter().copied())
}

pub(super) fn accepts_requirement(
    action: &str,
    fact: &SourceActionFact,
    requirement: &str,
) -> bool {
    action != "DocSearchQueryChanged"
        || fact.path != DISPATCH
        || fact.sha256 != DISPATCH_SHA
        || fact.span != QUERY_RELAY
        || requirement == "preview.side-rail.search-toggle"
}

#[cfg(test)]
#[path = "reviewed_doc_search_toggle_tests.rs"]
mod tests;
