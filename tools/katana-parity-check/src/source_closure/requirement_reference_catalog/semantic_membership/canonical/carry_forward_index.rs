use std::collections::BTreeMap;

use super::super::{branch_anchors::BaselineAnchors, file_graph::FileGraph, verified_reexports};
use super::{MappingState, identity};
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, SourceClosureArtifact},
    edge_model::{LexicalResolutionStatus, SourceClosureFile},
    requirement_reference_catalog::semantic_membership::retention::Record,
};

const RETAINED_RECORD: &str = "kle.stage-a.retained-record.v1";

struct SourceRecord<'a> {
    ordinal: usize,
    digest: String,
    source_sha256: &'a str,
    has_resolved_incoming_edges: bool,
    graph: FileGraph,
}

#[derive(Default)]
pub(super) struct CurrentRecords<'a> {
    branches: BTreeMap<&'a str, Vec<(usize, String)>>,
    source_anchors: BTreeMap<String, Vec<usize>>,
    files: BTreeMap<&'a str, Vec<SourceRecord<'a>>>,
    reexports: BTreeMap<String, FileGraph>,
}

impl<'a> CurrentRecords<'a> {
    pub(super) fn build(
        source: &'a SourceClosureArtifact,
        branches: &'a BranchCatalogArtifact,
    ) -> Result<Self, String> {
        let mut records = Self {
            source_anchors: super::super::branch_anchors::current(source, branches)?,
            reexports: verified_reexports::capture(source)?,
            ..Self::default()
        };
        for (ordinal, branch) in branches.branches.iter().enumerate() {
            records
                .branches
                .entry(&branch.branch_id)
                .or_default()
                .push((ordinal, identity::digest(RETAINED_RECORD, branch)?));
        }
        for (ordinal, file) in source.files.iter().enumerate() {
            records.add_file(ordinal, file)?;
        }
        Ok(records)
    }

    fn add_file(&mut self, ordinal: usize, file: &'a SourceClosureFile) -> Result<(), String> {
        let value = serde_json::to_value(file).map_err(|error| error.to_string())?;
        self.files
            .entry(&file.path)
            .or_default()
            .push(SourceRecord {
                ordinal,
                digest: identity::digest(RETAINED_RECORD, &value)?,
                source_sha256: &file.sha256,
                graph: FileGraph::from_file(file)?,
                has_resolved_incoming_edges: file.incoming_edges.iter().all(|edge| {
                    edge.to_path.as_deref() == Some(file.path.as_str())
                        && matches!(
                            edge.lexical_resolution,
                            None | Some(LexicalResolutionStatus::Local)
                        )
                }),
            });
        Ok(())
    }

    pub(super) fn locate(
        &self,
        kind: &str,
        record: &Record,
        no_historical_reasons: bool,
    ) -> (MappingState, Option<String>) {
        if kind == "source_files" {
            return self.locate_file(record, no_historical_reasons);
        }
        if matches!(kind, "branches" | "unclassified_branch_ids" | "t2_unbound")
            && let Some(locator) = self.locate_branch(record)
        {
            return (MappingState::MappedOpen, Some(locator));
        }
        (MappingState::UnmappedOpen, None)
    }

    fn locate_file(
        &self,
        record: &Record,
        no_historical_reasons: bool,
    ) -> (MappingState, Option<String>) {
        let Some([current]) = self.files.get(record.id.as_str()).map(Vec::as_slice) else {
            return (MappingState::UnmappedOpen, None);
        };
        if current.digest != record.record_sha256 {
            return (MappingState::UnmappedOpen, None);
        }
        /* WHY: 同一ファイル記録の保存を確認しても、古い未解決理由や分岐の証明は引き継がない。 */
        let state = if no_historical_reasons && current.has_resolved_incoming_edges {
            MappingState::SourceFilePreserved
        } else {
            MappingState::MappedOpen
        };
        (
            state,
            Some(format!("/source_closure/files/{}", current.ordinal)),
        )
    }

    pub(super) fn locate_file_anchor(&self, path: &str, source_sha256: &str) -> Option<String> {
        let [current] = self.files.get(path)?.as_slice() else {
            return None;
        };
        (current.source_sha256 == source_sha256)
            .then(|| format!("/source_closure/files/{}", current.ordinal))
    }

    pub(super) fn locate_changed_file(
        &self,
        path: &str,
        no_historical_reasons: bool,
        baseline: &BaselineAnchors,
    ) -> (MappingState, Option<String>) {
        let Some(locator) = baseline
            .files
            .get(path)
            .and_then(|sha| self.locate_file_anchor(path, sha))
        else {
            return (MappingState::UnmappedOpen, None);
        };
        let state = if no_historical_reasons && self.preserves_file_graph(path, baseline) {
            MappingState::SourceFileEdgesVerified
        } else {
            MappingState::MappedOpen
        };
        (state, Some(locator))
    }

    fn preserves_file_graph(&self, path: &str, baseline: &BaselineAnchors) -> bool {
        let Some([record]) = self.files.get(path).map(Vec::as_slice) else {
            return false;
        };
        let Some(previous) = baseline.file_graphs.get(path) else {
            return false;
        };
        record.has_resolved_incoming_edges
            && record
                .graph
                .preserves(previous, self.reexports.get(path), |caller| {
                    let Some([current]) = self.files.get(caller).map(Vec::as_slice) else {
                        return false;
                    };
                    baseline.files.get(caller).map(String::as_str) == Some(current.source_sha256)
                })
    }

    pub(super) fn locate_source_anchor(&self, anchor: &str) -> Option<String> {
        match self.source_anchors.get(anchor).map(Vec::as_slice)? {
            [ordinal] => Some(format!("/branch_catalog/branches/{ordinal}")),
            _ => None,
        }
    }

    fn locate_branch(&self, record: &Record) -> Option<String> {
        let mut matching = self
            .branches
            .get(record.id.as_str())?
            .iter()
            .filter(|(_, digest)| digest == &record.record_sha256);
        let (ordinal, _) = matching.next()?;
        matching
            .next()
            .is_none()
            .then(|| format!("/branch_catalog/branches/{ordinal}"))
    }
}

#[cfg(test)]
#[path = "carry_forward_index_tests.rs"]
mod tests;
