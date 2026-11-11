use std::collections::BTreeMap;

use super::{MappingState, identity};
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, SourceClosureArtifact},
    edge_model::{LexicalResolutionStatus, SourceClosureFile},
    requirement_reference_catalog::semantic_membership::retention::Record,
};

const RETAINED_RECORD: &str = "kle.stage-a.retained-record.v1";

struct SourceRecord {
    ordinal: usize,
    digest: String,
    has_resolved_incoming_edges: bool,
}

#[derive(Default)]
pub(super) struct CurrentRecords<'a> {
    branches: BTreeMap<&'a str, Vec<(usize, String)>>,
    source_anchors: BTreeMap<String, Vec<usize>>,
    files: BTreeMap<&'a str, Vec<SourceRecord>>,
}

impl<'a> CurrentRecords<'a> {
    pub(super) fn build(
        source: &'a SourceClosureArtifact,
        branches: &'a BranchCatalogArtifact,
    ) -> Result<Self, String> {
        let mut records = Self {
            source_anchors: super::super::branch_anchors::current(source, branches)?,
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
