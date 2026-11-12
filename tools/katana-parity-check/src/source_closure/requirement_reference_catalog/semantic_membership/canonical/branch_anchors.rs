use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;
use serde_json::Value;

use super::{file_graph::FileGraph, identity};
use crate::source_closure::artifact_model::{
    BranchCatalogArtifact, BranchRecord, SourceClosureArtifact,
};
use crate::source_closure::edge_model::SourceClosureFile;

pub(super) struct BaselineAnchors {
    pub(super) files: BTreeMap<String, String>,
    pub(super) file_graphs: BTreeMap<String, FileGraph>,
    pub(super) branches: BTreeMap<String, String>,
}

pub(super) fn baseline(value: &Value) -> Result<BaselineAnchors, String> {
    let (digests, file_graphs) = retained_files(value)?;
    let mut ids = BTreeMap::new();
    let mut anchors = BTreeSet::new();
    for value in retained_array(value, "/branch_catalog/branches")? {
        let branch = BranchRecord::deserialize(value).map_err(|error| error.to_string())?;
        let digest = digests
            .get(branch.file.as_str())
            .ok_or("retained branch has no source file")?;
        let anchor = key(&branch, digest)?;
        if !anchors.insert(anchor.clone()) || ids.insert(branch.branch_id, anchor).is_some() {
            return Err("retained branch source identity is ambiguous".into());
        }
    }
    Ok(BaselineAnchors {
        files: digests,
        file_graphs,
        branches: ids,
    })
}

type RetainedFiles = (BTreeMap<String, String>, BTreeMap<String, FileGraph>);

fn retained_files(value: &Value) -> Result<RetainedFiles, String> {
    let mut digests = BTreeMap::new();
    let mut graphs = BTreeMap::new();
    for file in retained_array(value, "/source_closure/files")? {
        let file = SourceClosureFile::deserialize(file).map_err(|error| error.to_string())?;
        let graph = FileGraph::from_file(&file)?;
        if digests.insert(file.path.clone(), file.sha256).is_some() {
            return Err("retained source has a duplicate path".into());
        }
        graphs.insert(file.path, graph);
    }
    Ok((digests, graphs))
}

fn retained_array<'a>(value: &'a Value, pointer: &str) -> Result<&'a [Value], String> {
    value
        .pointer(pointer)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .ok_or_else(|| format!("retained source array is missing: {pointer}"))
}

pub(super) fn current(
    source: &SourceClosureArtifact,
    branches: &BranchCatalogArtifact,
) -> Result<BTreeMap<String, Vec<usize>>, String> {
    let digests = file_hashes(source);
    let mut anchors = BTreeMap::<_, Vec<_>>::new();
    for (ordinal, branch) in branches.branches.iter().enumerate() {
        if let Some(Some(digest)) = digests.get(branch.file.as_str()) {
            anchors
                .entry(key(branch, digest)?)
                .or_default()
                .push(ordinal);
        }
    }
    Ok(anchors)
}

pub(super) fn file_hashes(source: &SourceClosureArtifact) -> BTreeMap<&str, Option<&str>> {
    let mut digests = BTreeMap::new();
    for file in &source.files {
        digests
            .entry(file.path.as_str())
            .and_modify(|entry| *entry = None)
            .or_insert(Some(file.sha256.as_str()));
    }
    digests
}

fn key(branch: &BranchRecord, file_sha256: &str) -> Result<String, String> {
    identity::digest(
        "kle.retained-branch-source-anchor.v1",
        &(
            &branch.file,
            file_sha256,
            &branch.symbol,
            &branch.span,
            &branch.kind,
            &branch.condition,
            &branch.source_excerpt_sha256,
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::key;
    use crate::source_closure::artifact_model::{BranchRecord, TextSpan};

    #[test]
    fn source_anchor_preserves_identity_across_branch_renumbering_only() -> Result<(), String> {
        let branch = BranchRecord {
            branch_id: "baseline-branch".into(),
            file: "crates/editor.rs".into(),
            symbol: "render".into(),
            span: TextSpan {
                start_line: 1,
                end_line: 2,
            },
            kind: "if".into(),
            condition: "if active {".into(),
            active_profile_ids: vec!["macos-latest".into()],
            inactive_profile_predicates: Vec::new(),
            outcomes: Vec::new(),
            incoming_edges: Vec::new(),
            source_excerpt_sha256: "fixed excerpt".into(),
        };
        let original = key(&branch, "fixed file")?;
        let mut moved = branch.clone();
        moved.branch_id = "current-branch".into();
        moved.active_profile_ids.push("ubuntu-latest".into());
        assert_eq!(key(&moved, "fixed file")?, original);
        assert_ne!(key(&moved, "changed file")?, original);
        moved.condition = "if disabled {".into();
        assert_ne!(key(&moved, "fixed file")?, original);
        Ok(())
    }
}
