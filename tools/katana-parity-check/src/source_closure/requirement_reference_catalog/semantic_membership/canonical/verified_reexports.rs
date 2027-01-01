use std::collections::BTreeMap;

use super::{branch_anchors::file_hashes, file_graph::FileGraph};
use crate::source_closure::{
    artifact_model::SourceClosureArtifact,
    edge_model::{ClosureEdge, LexicalResolutionStatus, SourceClosureFile},
    operational_input::FIXED_KATANA_REVISION,
    path_resolution::verified_reexport_path,
};

pub(super) fn capture(
    source: &SourceClosureArtifact,
) -> Result<BTreeMap<String, FileGraph>, String> {
    if source.root.katana_revision != FIXED_KATANA_REVISION {
        return Ok(BTreeMap::new());
    }
    let files = source
        .files
        .iter()
        .map(|file| (file.path.as_str(), file))
        .collect::<BTreeMap<_, _>>();
    projected_edges(source)
        .into_iter()
        .map(|(path, edges)| {
            let file = files
                .get(path.as_str())
                .ok_or("reviewed reexport module is absent")?;
            Ok((path, FileGraph::from_edges(file, &edges)?))
        })
        .collect()
}

fn projected_edges(source: &SourceClosureArtifact) -> BTreeMap<String, Vec<ClosureEdge>> {
    let digests = file_hashes(source);
    let mut groups = BTreeMap::<String, Vec<ClosureEdge>>::new();
    for file in &source.files {
        for edge in &file.incoming_edges {
            if let Some(previous) = previous_edge(file, edge, &digests) {
                let mut projected = edge.clone();
                projected.to_path = Some(previous.clone());
                groups.entry(previous).or_default().push(projected);
            }
        }
    }
    groups
}

fn previous_edge(
    file: &SourceClosureFile,
    edge: &ClosureEdge,
    digests: &BTreeMap<&str, Option<&str>>,
) -> Option<String> {
    if edge.to_path.as_deref() != Some(file.path.as_str())
        || edge.lexical_resolution != Some(LexicalResolutionStatus::Local)
        || !matches!(edge.kind.as_str(), "call" | "use")
    {
        return None;
    }
    verified_reexport_path(&file.path, edge.to_symbol.as_deref()?, |path, sha| {
        digests.get(path).copied().flatten() == Some(sha)
    })
}
