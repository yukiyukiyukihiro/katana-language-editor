use super::{ClosureEdge, FileGraph, SourceClosureFile};
use crate::source_closure::edge_model::LexicalResolutionStatus;

fn edge(id: &str) -> ClosureEdge {
    ClosureEdge {
        id: id.into(),
        from_file: "caller.rs".into(),
        kind: "call".into(),
        from_symbol: "render".into(),
        to_path: Some("target.rs".into()),
        to_symbol: Some("view".into()),
        lexical_resolution: Some(LexicalResolutionStatus::Local),
        span: "katana:caller.rs:1:1-1:4".into(),
    }
}

fn file(edges: Vec<ClosureEdge>) -> SourceClosureFile {
    SourceClosureFile {
        path: "target.rs".into(),
        sha256: "fixed file".into(),
        incoming_edges: edges,
        classification: "shared".into(),
        classification_rationale: "fixed role".into(),
    }
}

#[test]
fn preserves_renumbered_edges_with_original_caller_and_multiplicity() -> Result<(), String> {
    let previous = FileGraph::from_file(&file(vec![edge("old-1"), edge("old-2")]))?;
    let current = FileGraph::from_file(&file(vec![edge("new-1"), edge("new-2")]))?;
    assert!(current.preserves(&previous, None, |caller| caller == "caller.rs"));
    assert!(!current.preserves(&previous, None, |_| false));
    assert!(
        !FileGraph::from_file(&file(vec![edge("new-1")]))?.preserves(&previous, None, |_| true)
    );
    Ok(())
}

#[test]
fn changed_edge_semantics_and_file_role_are_rejected() -> Result<(), String> {
    let previous = FileGraph::from_file(&file(vec![edge("old")]))?;
    let mut changed = edge("new");
    changed.lexical_resolution = Some(LexicalResolutionStatus::Unresolved);
    assert!(!FileGraph::from_file(&file(vec![changed]))?.preserves(&previous, None, |_| true));
    let mut changed = file(vec![edge("new")]);
    changed.classification_rationale = "changed role".into();
    assert!(!FileGraph::from_file(&changed)?.preserves(&previous, None, |_| true));
    Ok(())
}

#[test]
fn verified_redirect_preserves_the_edge_without_counting_two_views_as_two_calls()
-> Result<(), String> {
    let prior = FileGraph::from_file(&file(vec![edge("original")]))?;
    let duplicate = FileGraph::from_file(&file(vec![edge("original"), edge("another")]))?;
    let direct = FileGraph::from_file(&file(vec![edge("direct")]))?;
    let empty = FileGraph::from_file(&file(vec![]))?;
    let redirected = FileGraph::from_file(&file(vec![edge("redirected")]))?;

    assert!(empty.preserves(&prior, Some(&redirected), |_| true));
    assert!(!empty.preserves(&prior, Some(&redirected), |_| false));
    assert!(!direct.preserves(&duplicate, Some(&redirected), |_| true));
    Ok(())
}
