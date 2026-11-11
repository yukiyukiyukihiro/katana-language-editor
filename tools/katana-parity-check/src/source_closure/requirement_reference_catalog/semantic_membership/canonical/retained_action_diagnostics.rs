use std::collections::BTreeMap;

use super::{branch_anchors, identity, validation_context::ValidationContext};
use crate::source_closure::{
    artifact_model::SourceClosureArtifact,
    requirement_reference_catalog::semantic_membership::retention::Record,
    source_action_binding::SourceActionUnresolved,
};

const RETAINED_RECORD: &str = "kle.stage-a.retained-record.v1";
const RETAINED_DIAGNOSTICS: &str = "/source_action_bindings/unresolved";
const CURRENT_DIAGNOSTICS: &str = "/source_candidates/source_action_unresolved";

#[derive(serde::Serialize)]
pub(in crate::source_closure) struct RetainedActionDiagnosticLink {
    retained_pointer: String,
    retained_record_sha256: String,
    current_pointer: String,
    source_path: String,
    source_sha256: String,
}

impl ValidationContext {
    pub(in crate::source_closure) fn retained_action_diagnostic_links(
        &self,
        source: &SourceClosureArtifact,
        current: &[SourceActionUnresolved],
    ) -> Result<Vec<RetainedActionDiagnosticLink>, String> {
        let set = self
            .baseline
            .sets
            .iter()
            .find(|set| set.pointer == RETAINED_DIAGNOSTICS)
            .ok_or("retained source action diagnostic set is missing")?;
        link(
            &set.records,
            &self.baseline_source_anchors.files,
            source,
            current,
        )
    }
}

type CurrentDiagnostics<'a> = BTreeMap<String, Vec<(usize, &'a str)>>;

fn link(
    retained: &[Record],
    retained_files: &BTreeMap<String, String>,
    source: &SourceClosureArtifact,
    current: &[SourceActionUnresolved],
) -> Result<Vec<RetainedActionDiagnosticLink>, String> {
    let current_files = branch_anchors::file_hashes(source);
    let positions = current_positions(current)?;
    let mut retained_count = BTreeMap::new();
    for record in retained {
        *retained_count
            .entry(record.record_sha256.as_str())
            .or_insert(0) += 1;
    }
    Ok(retained
        .iter()
        .filter_map(|record| {
            if retained_count.get(record.record_sha256.as_str()) != Some(&1) {
                return None;
            }
            link_record(record, retained_files, &current_files, &positions)
        })
        .collect())
}

fn current_positions(current: &[SourceActionUnresolved]) -> Result<CurrentDiagnostics<'_>, String> {
    let mut positions = BTreeMap::<_, Vec<_>>::new();
    for (ordinal, record) in current.iter().enumerate() {
        let value = serde_json::to_value(record).map_err(|error| error.to_string())?;
        let digest = identity::digest(RETAINED_RECORD, &value)?;
        positions
            .entry(digest)
            .or_default()
            .push((ordinal, record.path.as_str()));
    }
    Ok(positions)
}

fn link_record(
    record: &Record,
    retained_files: &BTreeMap<String, String>,
    current_files: &BTreeMap<&str, Option<&str>>,
    positions: &CurrentDiagnostics<'_>,
) -> Option<RetainedActionDiagnosticLink> {
    let [(ordinal, path)] = positions.get(&record.record_sha256)?.as_slice() else {
        return None;
    };
    if *path != record.id {
        return None;
    }
    let source_sha = retained_files.get(*path)?;
    if current_files.get(*path).copied().flatten() != Some(source_sha.as_str()) {
        return None;
    }
    Some(RetainedActionDiagnosticLink {
        retained_pointer: record.pointer.clone(),
        retained_record_sha256: record.record_sha256.clone(),
        current_pointer: format!("{CURRENT_DIAGNOSTICS}/{ordinal}"),
        source_path: (*path).to_owned(),
        source_sha256: source_sha.clone(),
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{RETAINED_RECORD, Record, current_positions, identity, link_record};

    #[test]
    fn typed_diagnostic_matches_the_authenticated_json_identity() -> Result<(), String> {
        let value = serde_json::json!({
            "kind": "unresolved_scan_edge",
            "source_edge_kind": "call",
            "source_edge_detail": null,
            "source_edge_resolution": null,
            "action_variant": null,
            "path": "editor.rs",
            "span": null,
            "reason": "unresolved"
        });
        let expected = identity::digest(RETAINED_RECORD, &value)?;
        let diagnostic = serde_json::from_value(value).map_err(|error| error.to_string())?;
        let current = [diagnostic];
        assert_eq!(
            current_positions(&current)?.get(&expected),
            Some(&vec![(0, "editor.rs")])
        );
        Ok(())
    }

    #[test]
    fn requires_one_matching_record_and_the_same_fixed_source_file() -> Result<(), String> {
        let path = "editor.rs";
        let record = Record {
            pointer: "/source_action_bindings/unresolved/0".into(),
            id: path.into(),
            record_sha256: "retained record".into(),
        };
        let retained = BTreeMap::from([(path.into(), "fixed source".into())]);
        let current = BTreeMap::from([(path, Some("fixed source"))]);
        let mut positions = BTreeMap::from([(record.record_sha256.clone(), vec![(1, path)])]);
        let found = link_record(&record, &retained, &current, &positions)
            .ok_or("identical source diagnostic must have a current position")?;
        assert_eq!(
            found.current_pointer,
            "/source_candidates/source_action_unresolved/1"
        );
        let changed = BTreeMap::from([(path, Some("different source"))]);
        assert!(link_record(&record, &retained, &changed, &positions).is_none());
        positions.insert(record.record_sha256.clone(), vec![(1, path), (2, path)]);
        assert!(link_record(&record, &retained, &current, &positions).is_none());
        Ok(())
    }
}
