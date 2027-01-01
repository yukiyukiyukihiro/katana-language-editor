use std::collections::BTreeMap;

use super::identity;
use crate::source_closure::edge_model::{ClosureEdge, SourceClosureFile};

type EdgeCounts = BTreeMap<String, usize>;

pub(super) struct FileGraph {
    classification: String,
    rationale: String,
    edges_by_caller: BTreeMap<String, EdgeCounts>,
}

impl FileGraph {
    pub(super) fn from_file(file: &SourceClosureFile) -> Result<Self, String> {
        Self::from_edges(file, &file.incoming_edges)
    }

    pub(super) fn from_edges(
        file: &SourceClosureFile,
        edges: &[ClosureEdge],
    ) -> Result<Self, String> {
        let mut edges_by_caller = BTreeMap::<_, EdgeCounts>::new();
        for edge in edges {
            let count = edges_by_caller
                .entry(edge.from_file.clone())
                .or_default()
                .entry(edge_identity(edge)?)
                .or_default();
            *count += 1;
        }
        Ok(Self {
            classification: file.classification.clone(),
            rationale: file.classification_rationale.clone(),
            edges_by_caller,
        })
    }

    pub(super) fn preserves(
        &self,
        previous: &Self,
        reexports: Option<&Self>,
        caller_unchanged: impl Fn(&str) -> bool,
    ) -> bool {
        self.classification == previous.classification
            && self.rationale == previous.rationale
            && previous.edges_by_caller.iter().all(|(caller, required)| {
                caller_unchanged(caller)
                    && required.iter().all(|(edge, count)| {
                        self.edge_count(caller, edge) >= *count
                            || reexports
                                .is_some_and(|graph| graph.edge_count(caller, edge) >= *count)
                    })
            })
    }

    fn edge_count(&self, caller: &str, edge: &str) -> usize {
        self.edges_by_caller
            .get(caller)
            .and_then(|edges| edges.get(edge))
            .copied()
            .unwrap_or_default()
    }
}

fn edge_identity(edge: &ClosureEdge) -> Result<String, String> {
    /* WHY: 採取時の連番を除き、呼び出し元・宛先・範囲・解決状態をすべて照合する。 */
    identity::digest(
        "kle.retained-incoming-edge.v1",
        &(
            &edge.from_file,
            &edge.kind,
            &edge.from_symbol,
            &edge.to_path,
            &edge.to_symbol,
            &edge.lexical_resolution,
            &edge.span,
        ),
    )
}

#[cfg(test)]
#[path = "file_graph_tests.rs"]
mod tests;
