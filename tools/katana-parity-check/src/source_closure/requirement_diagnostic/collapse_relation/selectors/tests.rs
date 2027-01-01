use super::{
    ACTIVE_OUTSIDE, BranchRecord, DISPATCH_END, DISPATCH_PATH, DISPATCH_START, select_branch,
};
use crate::source_closure::artifact_model::TextSpan;
use crate::source_closure::source_action_binding::SourceActionFact;

#[test]
fn dispatch_span_parses_real_catalogue_coordinates() {
    let mut fact = SourceActionFact {
        path: DISPATCH_PATH.into(),
        span: format!("katana:{DISPATCH_PATH}:109:12-111:13"),
        sha256: String::new(),
    };
    assert!(fact.matches_line_range(DISPATCH_PATH, DISPATCH_START, DISPATCH_END));
    assert!(!fact.matches_line_range(DISPATCH_PATH, DISPATCH_END, DISPATCH_START));
    fact.span.push_str(":bad");
    assert!(!fact.matches_line_range(DISPATCH_PATH, DISPATCH_START, DISPATCH_END));
}

#[test]
fn catalogue_guard_requires_unique_exact_role() -> Result<(), String> {
    let expected = &ACTIVE_OUTSIDE;
    let mut branch = BranchRecord {
        branch_id: "fixture".into(),
        file: expected.path.into(),
        symbol: expected.symbol.into(),
        span: TextSpan {
            start_line: expected.start,
            end_line: expected.end,
        },
        kind: expected.kind.into(),
        condition: expected.condition.into(),
        active_profile_ids: Vec::new(),
        inactive_profile_predicates: Vec::new(),
        outcomes: Vec::new(),
        incoming_edges: Vec::new(),
        source_excerpt_sha256: String::new(),
    };
    assert_eq!(
        select_branch(std::slice::from_ref(&branch), expected)?.branch_id,
        "fixture"
    );
    assert!(select_branch(&[branch.clone(), branch.clone()], expected).is_err());
    branch.condition = "group_members.contains(&path_str)".into();
    assert!(select_branch(&[branch], expected).is_err());
    Ok(())
}
