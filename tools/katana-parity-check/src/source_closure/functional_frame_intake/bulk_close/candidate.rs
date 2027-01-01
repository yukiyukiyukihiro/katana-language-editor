use super::{Binding, Case, checked, checked_binding_digest, safe_root};
use crate::source_closure::structured_leaf_candidates::StructuredLeafCandidate;
use std::path::Path;

pub(in crate::source_closure) fn bulk_close_candidate_input(
    artifact_dir: &Path,
    case: Case,
    candidate: &StructuredLeafCandidate,
) -> Result<String, String> {
    let root = safe_root(artifact_dir)?;
    let result = checked(&root, case, true)?;
    check_candidate_anchors(&result, case, candidate)?;
    checked_binding_digest(&root, &result)
}

fn check_candidate_anchors(
    result: &Binding,
    case: Case,
    candidate: &StructuredLeafCandidate,
) -> Result<(), String> {
    let [menu, dispatch, ..] = result.source.as_slice() else {
        return Err("bulk-close binding lacks reviewed menu and dispatch anchors".into());
    };
    let binding = &candidate.requirement_binding;
    let route = &candidate.route;
    if route.action_variant != case.action()
        || binding.source_path != menu.path
        || binding.source_sha256 != menu.source_sha256
        || (binding.span_start_line, binding.span_end_line) != (menu.start_line, menu.end_line)
        || route.construction.sha256 != menu.source_sha256
        || route.dispatch.sha256 != dispatch.source_sha256
        || !route.dispatch.matches_line_range(
            &dispatch.path,
            dispatch.start_line,
            dispatch.end_line,
        )
    {
        return Err("bulk-close candidate differs from the observed source binding".into());
    }
    Ok(())
}
