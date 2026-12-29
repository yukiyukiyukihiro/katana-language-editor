use super::source::{ParsedSpan, branch_condition};
use crate::source_closure::fingerprint::sha256_hex;
use crate::source_closure::model::{
    BranchRecord, ClosureEdge, InactiveProfilePredicate, ProfileRecord, TextSpan,
};

pub(super) fn from_edge(
    edge: &ClosureEdge,
    profiles: &[ProfileRecord],
    source: &str,
    scopes: &super::cfg_scope::CfgScopeIndex,
) -> Result<BranchRecord, String> {
    let parsed_span = validate_edge_site(edge, scopes)?;
    let condition = source_condition(edge, source, &parsed_span)?;
    let text_span = TextSpan {
        start_line: parsed_span.start_line,
        end_line: parsed_span.end_line,
    };
    let inactive_profile_predicates =
        branch_inactive_predicates(edge, &parsed_span, profiles, scopes);
    let active_profile_ids = active_profile_ids(profiles, &inactive_profile_predicates);
    let id_facts = format!(
        "{}\0{}\0{}\0{}\0{}\0{}",
        edge.from_file, edge.from_symbol, edge.span, edge.kind, condition, edge.id
    );
    let branch_id = format!("branch:{}", sha256_hex(id_facts.as_bytes()));
    Ok(BranchRecord {
        branch_id,
        file: edge.from_file.clone(),
        symbol: edge.from_symbol.clone(),
        span: text_span,
        kind: edge.kind.clone(),
        condition: condition.clone(),
        active_profile_ids,
        inactive_profile_predicates,
        outcomes: vec![],
        incoming_edges: vec![edge.id.clone()],
        source_excerpt_sha256: sha256_hex(condition.as_bytes()),
    })
}

fn validate_edge_site(
    edge: &ClosureEdge,
    scopes: &super::cfg_scope::CfgScopeIndex,
) -> Result<ParsedSpan, String> {
    let parsed_span = ParsedSpan::parse(&edge.span)?;
    let canonical_span = format!(
        "katana:{}:{}:{}-{}:{}",
        edge.from_file,
        parsed_span.start_line,
        parsed_span.start_column,
        parsed_span.end_line,
        parsed_span.end_column
    );
    if edge.span != canonical_span {
        return Err(format!(
            "branch catalog source extraction failed: file={} edge_id={} kind={} span={}: span source file/coordinates mismatch",
            edge.from_file, edge.id, edge.kind, edge.span
        ));
    }
    let kind = crate::source_closure::scan_state::ControlFlowKind::parse(&edge.kind)
        .ok_or_else(|| format!("unknown branch kind: {}", edge.kind))?;
    if !scopes.contains_site(kind, &parsed_span) || !scopes.matches_source_edge(edge, &parsed_span)
    {
        return Err(format!(
            "branch catalog source extraction failed: file={} edge_id={} kind={} span={}: no exact AST kind/span site",
            edge.from_file, edge.id, edge.kind, edge.span
        ));
    }
    Ok(parsed_span)
}

fn source_condition(edge: &ClosureEdge, source: &str, span: &ParsedSpan) -> Result<String, String> {
    let condition = branch_condition(&edge.kind, edge.to_symbol.as_deref(), source, span)
        .map_err(|error| {
        format!(
            "branch catalog source extraction failed: file={} edge_id={} kind={} span={}: {error}",
            edge.from_file, edge.id, edge.kind, edge.span
        )
    })?;
    Ok(if edge.kind == "cfg" {
        crate::source_closure::ast_resolution::normalize_rust_tokens(&condition)
            .map_err(|error| format!("invalid cfg token stream for {}: {error}", edge.id))?
    } else {
        condition
    })
}

fn branch_inactive_predicates(
    edge: &ClosureEdge,
    parsed_span: &ParsedSpan,
    profiles: &[ProfileRecord],
    scopes: &super::cfg_scope::CfgScopeIndex,
) -> Vec<InactiveProfilePredicate> {
    let mut inactive_profile_predicates = inactive_profile_predicates(edge, parsed_span, profiles);
    for guard in scopes.enclosing(parsed_span) {
        let span = ParsedSpan {
            start_line: guard.attribute_span.start().line,
            start_column: guard.attribute_span.start().column,
            end_line: guard.attribute_span.end().line,
            end_column: guard.attribute_span.end().column,
        };
        let mut guard_edge = edge.clone();
        guard_edge.kind = "cfg".into();
        guard_edge.to_symbol = Some(guard.predicate.clone());
        inactive_profile_predicates.extend(inactive_profile_predicates_for_guard(
            &guard_edge,
            &span,
            profiles,
        ));
    }
    inactive_profile_predicates.sort_by(|left, right| {
        (&left.profile_id, &left.predicate).cmp(&(&right.profile_id, &right.predicate))
    });
    inactive_profile_predicates.dedup_by(|left, right| {
        left.profile_id == right.profile_id && left.predicate == right.predicate
    });
    inactive_profile_predicates
}

fn active_profile_ids(
    profiles: &[ProfileRecord],
    inactive: &[InactiveProfilePredicate],
) -> Vec<String> {
    let inactive_profile_ids = inactive
        .iter()
        .map(|predicate| predicate.profile_id.as_str())
        .collect::<std::collections::BTreeSet<_>>();
    profiles
        .iter()
        .map(|profile| profile.id.clone())
        .filter(|profile_id| !inactive_profile_ids.contains(profile_id.as_str()))
        .collect()
}

fn inactive_profile_predicates(
    edge: &ClosureEdge,
    span: &ParsedSpan,
    profiles: &[ProfileRecord],
) -> Vec<InactiveProfilePredicate> {
    if edge.kind != "cfg" {
        return vec![];
    }
    inactive_profile_predicates_for_guard(edge, span, profiles)
}

fn inactive_profile_predicates_for_guard(
    edge: &ClosureEdge,
    span: &ParsedSpan,
    profiles: &[ProfileRecord],
) -> Vec<InactiveProfilePredicate> {
    let Some(predicate) = edge.to_symbol.as_deref() else {
        return vec![];
    };
    let cfg_span = format!("{}:{}:{}", edge.from_file, span.start_line, span.end_line);
    let cfg_id = format!(
        "cfg:{}",
        sha256_hex(format!("{}\0{}\0{}", edge.from_file, cfg_span, predicate).as_bytes())
    );
    let mut inactive = profiles
        .iter()
        .flat_map(|profile| {
            profile
                .inactive_cfg_edges
                .iter()
                .filter(|inactive| inactive.edge_id == cfg_id)
                .map(|inactive| InactiveProfilePredicate {
                    profile_id: profile.id.clone(),
                    predicate: inactive.predicate.clone(),
                })
        })
        .collect::<Vec<_>>();
    inactive.sort_by(|left, right| {
        left.profile_id
            .cmp(&right.profile_id)
            .then(left.predicate.cmp(&right.predicate))
    });
    inactive
}

#[cfg(test)]
#[path = "record_tests.rs"]
mod tests;
