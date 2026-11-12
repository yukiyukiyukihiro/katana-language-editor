use super::{CONSTRUCTION, DEFINITION, DISPATCH, SourceActionFact, verify_action_fact};

#[test]
fn reviewed_update_buffer_requires_the_pinned_construction_span_and_digest() {
    let mut fact = SourceActionFact {
        path: CONSTRUCTION.path.into(),
        sha256: CONSTRUCTION.sha.into(),
        span: CONSTRUCTION.span.into(),
    };
    assert!(verify_action_fact(&CONSTRUCTION, &fact).is_ok());
    assert!(verify_action_fact(&DISPATCH, &fact).is_err());
    assert!(verify_action_fact(&DEFINITION, &fact).is_err());
    fact.span = fact.span.replace("184:26", "182:26");
    assert!(verify_action_fact(&CONSTRUCTION, &fact).is_err());
}
