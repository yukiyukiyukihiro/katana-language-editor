use super::super::super::scan_state::{DispatchArm, HandlerCallFact, MethodDefinition, ScanState};

pub(in crate::source_closure::action_origins) fn resolve_handler_definition<'a>(
    arm: &DispatchArm,
    state: &'a ScanState,
    reasons: &mut Vec<String>,
) -> Option<&'a MethodDefinition> {
    let call = single_handler_call(arm)?;
    let method = handler_method(call, reasons)?;
    let inherent = inherent_handler_candidates(method, state, reasons)?;
    let Some(receiver_type) = arm.receiver_type.as_deref() else {
        reasons.push(format!(
            "receiver-incompatible handler call self.{method} has no enclosing impl self type"
        ));
        return None;
    };
    let same_type = inherent
        .into_iter()
        .filter(|definition| definition.receiver_type == receiver_type)
        .collect::<Vec<_>>();
    resolve_compatible_definition(method, same_type, reasons)
}

fn single_handler_call(arm: &DispatchArm) -> Option<&HandlerCallFact> {
    (arm.handler_call_facts.len() == 1).then(|| &arm.handler_call_facts[0])
}

fn handler_method<'a>(call: &'a HandlerCallFact, reasons: &mut Vec<String>) -> Option<&'a str> {
    let Some(method) = call.method.as_deref() else {
        reasons.push("handler call is static/path-shaped, not self method syntax".to_string());
        return None;
    };
    if call.kind != "self_method" {
        reasons.push("handler receiver is not self".to_string());
        return None;
    }
    Some(method)
}

fn inherent_handler_candidates<'a>(
    method: &str,
    state: &'a ScanState,
    reasons: &mut Vec<String>,
) -> Option<Vec<&'a MethodDefinition>> {
    let candidates = state
        .method_definitions
        .iter()
        .filter(|definition| definition.method == method)
        .collect::<Vec<_>>();
    let inherent = candidates
        .iter()
        .filter(|definition| definition.inherent)
        .copied()
        .collect::<Vec<_>>();
    if inherent.is_empty() {
        if candidates.is_empty() {
            reasons.push(format!(
                "missing inherent handler definition for self.{method}"
            ));
        } else {
            reasons.push(format!("trait-only handler definition for self.{method}"));
        }
        return None;
    }
    Some(inherent)
}

fn resolve_compatible_definition<'a>(
    method: &str,
    same_type: Vec<&'a MethodDefinition>,
    reasons: &mut Vec<String>,
) -> Option<&'a MethodDefinition> {
    if same_type.is_empty() {
        reasons.push(format!(
            "receiver-incompatible inherent handler definition for self.{method}"
        ));
        return None;
    }
    if same_type
        .iter()
        .any(|definition| definition.receiver_shape == "static")
    {
        reasons.push(format!(
            "static inherent handler definition for self.{method}"
        ));
        return None;
    }
    resolve_single_compatible_definition(method, filter_compatible_receivers(same_type), reasons)
}

fn filter_compatible_receivers(same_type: Vec<&MethodDefinition>) -> Vec<&MethodDefinition> {
    same_type
        .into_iter()
        .filter(|definition| {
            matches!(
                definition.receiver_shape.as_str(),
                "self" | "&self" | "&mut self"
            )
        })
        .collect()
}

fn resolve_single_compatible_definition<'a>(
    method: &str,
    compatible: Vec<&'a MethodDefinition>,
    reasons: &mut Vec<String>,
) -> Option<&'a MethodDefinition> {
    if compatible.len() != 1 {
        if compatible.is_empty() {
            reasons.push(format!(
                "receiver-incompatible inherent handler definition for self.{method}"
            ));
        } else {
            reasons.push(format!(
                "duplicate inherent handler definitions for self.{method}"
            ));
        }
        return None;
    }
    compatible.first().copied()
}
