use super::{
    identity, requirement_anchors::CurrentRequirements, validation_context::ValidationContext,
};
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, SourceClosureArtifact},
    requirement_reference_catalog::model::Catalog,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[path = "carry_forward_index.rs"]
mod index;
use index::CurrentRecords;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RetainedReason {
    pub(super) pointer: String,
    pub(super) canonical_value: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CarryForwardObligation {
    pub(super) baseline_actual_bytes_sha256: String,
    pub(super) set_ordinal: usize,
    pub(super) record_ordinal: usize,
    pub(super) set_kind: String,
    pub(super) pointer: String,
    pub(super) id: String,
    pub(super) record_sha256: String,
    pub(super) original_reasons: Vec<RetainedReason>,
    pub(super) mapping_state: MappingState,
    pub(super) current_locator: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum MappingState {
    MappedOpen,
    UnmappedOpen,
    SourceFilePreserved,
    SourceFileEdgesVerified,
}

impl CarryForwardObligation {
    pub(super) fn is_open(&self) -> bool {
        !matches!(
            self.mapping_state,
            MappingState::SourceFilePreserved | MappingState::SourceFileEdgesVerified
        )
    }
}

const KINDS: [&str; 10] = [
    "root",
    "requirement_rows",
    "inventory_entries",
    "source_files",
    "branches",
    "unclassified_branch_ids",
    "t2_unbound",
    "t2_unresolved",
    "t3_unresolved",
    "semantic_rows_subset",
];

pub(super) fn build(
    context: &ValidationContext,
    source: &SourceClosureArtifact,
    branches: &BranchCatalogArtifact,
    references: &Catalog,
) -> Result<Vec<CarryForwardObligation>, String> {
    if context.baseline.sets.len() != KINDS.len() {
        return Err("baseline must contain ten ordered sets".into());
    }
    let current = CurrentRecords::build(source, branches)?;
    let requirements = CurrentRequirements::new(references);
    let mut obligations = Vec::new();
    for (set_ordinal, set) in context.baseline.sets.iter().enumerate() {
        for (record_ordinal, record) in set.records.iter().enumerate() {
            obligations.push(project_obligation(
                context,
                record,
                set_ordinal,
                record_ordinal,
                &current,
                &requirements,
            ));
        }
    }
    Ok(obligations)
}

pub(super) fn collect_reasons(
    value: &Value,
    pointer: &str,
    out: &mut Vec<RetainedReason>,
) -> Result<(), String> {
    match value {
        Value::Object(fields) => {
            for (name, child) in fields {
                let escaped = name.replace('~', "~0").replace('/', "~1");
                let path = format!("{pointer}/{escaped}");
                if name.contains("unresolved") || name.contains("reason") {
                    out.push(RetainedReason {
                        pointer: path,
                        canonical_value: String::from_utf8(identity::canonical(child)?)
                            .map_err(|error| error.to_string())?,
                    });
                } else {
                    collect_reasons(child, &path, out)?;
                }
            }
        }
        Value::Array(values) => {
            for (n, child) in values.iter().enumerate() {
                collect_reasons(child, &format!("{pointer}/{n}"), out)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn project_obligation(
    context: &ValidationContext,
    record: &super::super::retention::Record,
    set_ordinal: usize,
    record_ordinal: usize,
    current: &CurrentRecords<'_>,
    requirements: &CurrentRequirements<'_>,
) -> CarryForwardObligation {
    let original_reasons = &context.retained_reasons[set_ordinal][record_ordinal];
    let kind = KINDS[set_ordinal];
    let (mapping_state, current_locator) =
        locate_current(context, record, kind, original_reasons.is_empty(), current);
    let (mapping_state, current_locator) = requirements
        .locate(context, record, kind)
        .map_or((mapping_state, current_locator), |locator| {
            (MappingState::MappedOpen, Some(locator))
        });
    CarryForwardObligation {
        baseline_actual_bytes_sha256: context.baseline.actual_bytes_sha256.clone(),
        set_ordinal,
        record_ordinal,
        set_kind: kind.into(),
        pointer: record.pointer.clone(),
        id: record.id.clone(),
        record_sha256: record.record_sha256.clone(),
        original_reasons: original_reasons.clone(),
        mapping_state,
        current_locator,
    }
}

fn locate_current(
    context: &ValidationContext,
    record: &super::super::retention::Record,
    kind: &str,
    no_historical_reasons: bool,
    current: &CurrentRecords<'_>,
) -> (MappingState, Option<String>) {
    let located = current.locate(kind, record, no_historical_reasons);
    if located.1.is_some() {
        return located;
    }
    let anchors = &context.baseline_source_anchors;
    if kind == "source_files" {
        return current.locate_changed_file(&record.id, no_historical_reasons, anchors);
    }
    let locator = match kind {
        "branches" | "unclassified_branch_ids" | "t2_unbound" => anchors
            .branches
            .get(&record.id)
            .and_then(|anchor| current.locate_source_anchor(anchor)),
        _ => None,
    };
    /* WHY: 同じ固定ソースへの対応を示し、旧記録の分類・到達性・未解決理由を保持する。 */
    locator.map_or(located, |pointer| (MappingState::MappedOpen, Some(pointer)))
}
