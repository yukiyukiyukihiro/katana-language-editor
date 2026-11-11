use super::super::super::scan_state::{
    DispatchArm, FreeFunctionDefinition, HandlerCallFact, ScanState,
};

pub(in crate::source_closure::action_origins) fn resolve_handler_path(
    arm: &DispatchArm,
    state: &ScanState,
    reasons: &mut Vec<String>,
) -> Option<String> {
    let call = single_handler_call(arm)?;
    if call.kind != "path" {
        return None;
    }
    if let Some(unresolved) = reject_path_resolution(arm, reasons) {
        return Some(unresolved);
    }
    let Some(function) = handler_function(call, reasons) else {
        return Some("handler_path_resolution=unresolved;reason=empty-function-path".to_string());
    };
    if let Some(unresolved) = reject_unresolved_path(call, reasons) {
        return Some(unresolved);
    }
    let candidates = free_function_candidates(call, function, state);
    if candidates.len() != 1 {
        return unresolved_path_candidates(call, candidates.len(), reasons);
    }
    resolve_unique_path_candidate(call, candidates[0], state, reasons)
}

fn single_handler_call(arm: &DispatchArm) -> Option<&HandlerCallFact> {
    (arm.handler_call_facts.len() == 1).then(|| &arm.handler_call_facts[0])
}

fn reject_path_resolution(arm: &DispatchArm, reasons: &mut Vec<String>) -> Option<String> {
    if arm
        .unresolved_reasons
        .iter()
        .any(|reason| reason.contains("nested") || reason.contains("multiple"))
    {
        reasons.push("handler path call is behind a branch or has multiple calls".to_string());
        return Some(
            "handler_path_resolution=unresolved;reason=branch-or-multiple-call".to_string(),
        );
    }
    None
}

fn handler_function<'a>(call: &'a HandlerCallFact, reasons: &mut Vec<String>) -> Option<&'a str> {
    let Some(function) = call.syntax.rsplit("::").next() else {
        reasons.push("handler path call has no function segment".to_string());
        return None;
    };
    Some(function)
}

fn reject_unresolved_path(call: &HandlerCallFact, reasons: &mut Vec<String>) -> Option<String> {
    if call
        .path_resolution
        .as_deref()
        .is_some_and(|resolution| resolution.starts_with("unresolved:"))
    {
        let reason = call
            .path_resolution
            .as_deref()
            .unwrap_or("unresolved path resolution");
        reasons.push(format!("handler path call remains unresolved: {reason}"));
        return Some(format!(
            "handler_path_resolution=unresolved;call={};call_span={};reason={reason}",
            call.syntax, call.span
        ));
    }
    None
}

fn free_function_candidates<'a>(
    call: &HandlerCallFact,
    function: &str,
    state: &'a ScanState,
) -> Vec<&'a FreeFunctionDefinition> {
    let mut candidates = state
        .free_function_definitions
        .iter()
        .filter(|definition| definition.function == function)
        .collect::<Vec<_>>();
    if let Some(target) = call.path_target.as_deref() {
        candidates.retain(|definition| definition.file == target);
    }
    candidates
}

fn unresolved_path_candidates(
    call: &HandlerCallFact,
    candidate_count: usize,
    reasons: &mut Vec<String>,
) -> Option<String> {
    let reason = if candidate_count == 0 {
        "no same-source-universe function candidate"
    } else {
        "multiple same-source-universe function candidates"
    };
    reasons.push(format!("handler path call unresolved: {reason}"));
    Some(format!(
        "handler_path_resolution=unresolved;call={};call_span={};reason={reason}",
        call.syntax, call.span
    ))
}

fn resolve_unique_path_candidate(
    call: &HandlerCallFact,
    candidate: &FreeFunctionDefinition,
    state: &ScanState,
    reasons: &mut Vec<String>,
) -> Option<String> {
    if free_function_is_recursive(candidate, state, &mut Vec::new()) {
        reasons.push("handler path call unresolved: recursive function route".to_string());
        return Some(format!(
            "handler_path_resolution=unresolved;call={};call_span={};reason=recursive-function-route;definition_file={};definition_symbol={};function_span={};source_span={}",
            call.syntax,
            call.span,
            candidate.file,
            candidate.symbol,
            candidate.function_span,
            candidate.source_span
        ));
    }
    Some(format!(
        "handler_path_resolution=provisional;call={};call_span={};definition_file={};definition_symbol={};function_span={};source_span={}",
        call.syntax,
        call.span,
        candidate.file,
        candidate.symbol,
        candidate.function_span,
        candidate.source_span
    ))
}

fn free_function_is_recursive(
    origin: &FreeFunctionDefinition,
    state: &ScanState,
    visited: &mut Vec<String>,
) -> bool {
    if visited.iter().any(|symbol| symbol == &origin.symbol) {
        return true;
    }
    visited.push(origin.symbol.clone());
    for call in &origin.direct_path_calls {
        let function = call.rsplit("::").next().unwrap_or(call);
        let candidates = state
            .free_function_definitions
            .iter()
            .filter(|definition| definition.function == function)
            .collect::<Vec<_>>();
        if candidates.len() == 1 && free_function_is_recursive(candidates[0], state, visited) {
            return true;
        }
    }
    visited.pop();
    false
}
