use super::super::scan_state::{DispatchArm, MethodDefinition, ScanState};
use super::{facts, resolution};

#[path = "routes_continuation.rs"]
mod continuation;
use continuation::continuation_route_facts;
pub(super) fn dispatch_route_fact(arm: &DispatchArm, state: &ScanState) -> String {
    let handlers = handler_calls_text(arm);
    let mut reasons = arm.unresolved_reasons.clone();
    let handler_definition = resolution::resolve_handler_definition(arm, state, &mut reasons);
    let path_resolution = resolution::resolve_handler_path(arm, state, &mut reasons);
    let handler_fact = handler_definition_fact(handler_definition);
    let body_fact = handler_body_fact(handler_definition, &mut reasons);
    let terminal_candidate_fact = terminal_candidate_fact(handler_definition);
    let branch_outcome_fact = branch_outcome_fact(handler_definition);
    let continuation_routes = dispatch_continuation_routes(handler_definition, state, &mut reasons);
    let call_fact = dispatch_call_fact(arm);
    let path_fact = path_resolution
        .unwrap_or_else(|| "handler_path_resolution=unresolved;candidate=<none>".to_string());
    render_dispatch_route(DispatchRouteSummary {
        arm,
        handlers: &handlers,
        handler_fact: &handler_fact,
        call_fact: &call_fact,
        path_fact: &path_fact,
        body_fact: &body_fact,
        terminal_candidate_fact: &terminal_candidate_fact,
        branch_outcome_fact: &branch_outcome_fact,
        continuation_routes: &continuation_routes,
        reasons: &reasons,
    })
}

fn dispatch_continuation_routes(
    handler: Option<&MethodDefinition>,
    state: &ScanState,
    reasons: &mut Vec<String>,
) -> String {
    let continuation_facts = handler.map_or_else(Vec::new, |definition| {
        continuation_route_facts(definition, state)
    });
    append_continuation_reasons(&continuation_facts, reasons);
    continuation_routes_text(&continuation_facts)
}

fn dispatch_call_fact(arm: &DispatchArm) -> String {
    arm.handler_call_facts.first().map_or_else(
        || "handler_call_fact=<none>".to_string(),
        facts::handler_call_fact_text,
    )
}

struct DispatchRouteSummary<'a> {
    arm: &'a DispatchArm,
    handlers: &'a str,
    handler_fact: &'a str,
    call_fact: &'a str,
    path_fact: &'a str,
    body_fact: &'a str,
    terminal_candidate_fact: &'a str,
    branch_outcome_fact: &'a str,
    continuation_routes: &'a str,
    reasons: &'a [String],
}

fn render_dispatch_route(summary: DispatchRouteSummary<'_>) -> String {
    format!(
        "provisional_forward_route;file={};dispatch_symbol={};dispatch_span={};action=AppAction::{};variant_pattern_span={};arm_span={};handlers={};{};{};{};{};{};{};{};unresolved={}",
        summary.arm.file,
        summary.arm.dispatch_symbol,
        summary.arm.dispatch_span,
        summary.arm.action_variant,
        summary.arm.variant_pattern_span,
        summary.arm.arm_span,
        summary.handlers,
        summary.handler_fact,
        summary.call_fact,
        summary.path_fact,
        summary.body_fact,
        summary.terminal_candidate_fact,
        summary.branch_outcome_fact,
        summary.continuation_routes,
        if summary.reasons.is_empty() {
            "none".to_string()
        } else {
            summary.reasons.join("|")
        }
    )
}

fn handler_calls_text(arm: &DispatchArm) -> String {
    if arm.handler_calls.is_empty() {
        "<none>".to_string()
    } else {
        arm.handler_calls.join("|")
    }
}

fn handler_definition_fact(definition: Option<&MethodDefinition>) -> String {
    definition.map_or_else(
        || "handler_definition=unresolved".to_string(),
        |definition| {
            format!(
                "handler_definition={}",
                facts::method_definition_text(definition)
            )
        },
    )
}

fn handler_body_fact(definition: Option<&MethodDefinition>, reasons: &mut Vec<String>) -> String {
    let Some(definition) = definition else {
        return "handler_body_fact=<unresolved-handler-definition>".to_string();
    };
    reasons.push("handler body final effect remains unclassified".to_string());
    reasons.extend(definition.body_unresolved.iter().cloned());
    if definition.body_facts.is_empty() {
        "handler_body_fact=<none>".to_string()
    } else {
        definition
            .body_facts
            .iter()
            .map(facts::handler_body_fact_text)
            .collect::<Vec<_>>()
            .join("|")
    }
}

fn terminal_candidate_fact(definition: Option<&MethodDefinition>) -> String {
    let Some(definition) = definition else {
        return "terminal_effect_candidate=<unresolved-handler-definition>".to_string();
    };
    if definition.terminal_effect_candidates.is_empty() {
        "terminal_effect_candidate=none;unresolved=no terminal-effect candidate facts".to_string()
    } else {
        definition
            .terminal_effect_candidates
            .iter()
            .map(facts::terminal_effect_candidate_text)
            .collect::<Vec<_>>()
            .join("|")
    }
}

fn branch_outcome_fact(definition: Option<&MethodDefinition>) -> String {
    let Some(definition) = definition else {
        return "branch_outcome_candidate=<unresolved-handler-definition>".to_string();
    };
    if definition.branch_outcome_candidates.is_empty() {
        "branch_outcome_candidate=none;unresolved=handler body has no indexed branch outcomes"
            .to_string()
    } else {
        definition
            .branch_outcome_candidates
            .iter()
            .map(facts::branch_outcome_candidate_text)
            .collect::<Vec<_>>()
            .join("|")
    }
}

fn append_continuation_reasons(facts: &[String], reasons: &mut Vec<String>) {
    reasons.extend(
        facts
            .iter()
            .filter(|fact| !fact.contains("status=provisional"))
            .cloned(),
    );
}

fn continuation_routes_text(facts: &[String]) -> String {
    if facts.is_empty() {
        "continuation_route=<none>".to_string()
    } else {
        facts.join("|")
    }
}
