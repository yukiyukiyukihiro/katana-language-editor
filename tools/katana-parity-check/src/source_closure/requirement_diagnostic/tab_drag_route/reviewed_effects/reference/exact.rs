use super::super::route_pins::ReviewedDragRoute;
use super::super::{DECISION, DISPATCH};
use super::required_source;
use crate::source_closure::{
    fingerprint::sha256_hex,
    source_action_binding::{SourceActionBindingReport, SourceActionFact},
    structured_leaf_candidates::StructuredLeafCandidate,
};

pub(super) fn verify(
    pin: &ReviewedDragRoute,
    candidate: &StructuredLeafCandidate,
    sources: &[(&str, &str, &str)],
) -> Result<(), String> {
    verify_binding(pin, candidate, sources)?;
    let route = &candidate.route;
    verify_fact(&route.construction, DECISION, pin.construction, sources)?;
    verify_fact(&route.dispatch, DISPATCH, "35:12-39:77", sources)?;
    verify_fact(
        &route.dispatch_variant_pattern,
        DISPATCH,
        "35:23-35:38",
        sources,
    )?;
    verify_fact(
        &route.definition,
        "crates/katana-ui/src/app_action_types.rs",
        "118:4-122:5",
        sources,
    )
}

fn verify_binding(
    pin: &ReviewedDragRoute,
    candidate: &StructuredLeafCandidate,
    sources: &[(&str, &str, &str)],
) -> Result<(), String> {
    let binding = &candidate.requirement_binding;
    if binding.short_reference != "crates/katana-ui/src/views/top_bar/tab_bar/**"
        || binding.branch_id.is_empty()
        || binding.source_excerpt_sha256 != pin.excerpt_sha
        || binding.source_sha256 != sha256_hex(required_source(sources, DECISION)?.as_bytes())
        || !candidate
            .route
            .requirement_binding_ids
            .contains(&SourceActionBindingReport::binding_id(binding))
    {
        return Err("tab drag reference branch differs from exact pin".into());
    }
    Ok(())
}

fn verify_fact(
    fact: &SourceActionFact,
    path: &str,
    span: &str,
    sources: &[(&str, &str, &str)],
) -> Result<(), String> {
    let bytes = required_source(sources, path)?;
    if fact.path != path
        || fact.sha256 != sha256_hex(bytes.as_bytes())
        || fact.span != format!("katana:{path}:{span}")
    {
        return Err(format!(
            "tab drag reference action fact differs: {path}:{span}"
        ));
    }
    Ok(())
}
