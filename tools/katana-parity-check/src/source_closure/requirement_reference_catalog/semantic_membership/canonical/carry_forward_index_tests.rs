use super::{
    CurrentRecords, LexicalResolutionStatus, MappingState, RETAINED_RECORD, Record,
    SourceClosureFile, identity,
};
use crate::source_closure::requirement_reference_catalog::semantic_membership::fixed_baseline;

fn baseline_file() -> Result<(SourceClosureFile, Record), String> {
    let bytes = fixed_baseline::baseline()?;
    let value =
        serde_json::from_slice::<serde_json::Value>(&bytes).map_err(|error| error.to_string())?;
    let pointer = "/source_closure/files/0";
    let file = value.pointer(pointer).ok_or("pinned source file missing")?;
    let decoded: SourceClosureFile =
        serde_json::from_value(file.clone()).map_err(|error| error.to_string())?;
    let record = Record {
        pointer: pointer.into(),
        id: decoded.path.clone(),
        record_sha256: identity::digest(RETAINED_RECORD, file)?,
    };
    Ok((decoded, record))
}

#[test]
fn exact_pinned_file_is_preserved_and_original_reasons_keep_it_open() -> Result<(), String> {
    let (file, record) = baseline_file()?;
    let mut index = CurrentRecords::default();
    index.add_file(0, &file)?;
    assert_eq!(
        index.locate("source_files", &record, true),
        (
            MappingState::SourceFilePreserved,
            Some(record.pointer.clone())
        ),
    );
    assert_eq!(
        index.locate("source_files", &record, false),
        (MappingState::MappedOpen, Some(record.pointer.clone())),
    );
    assert_eq!(
        index.locate("t2_unresolved", &record, true),
        (MappingState::UnmappedOpen, None),
    );
    Ok(())
}

#[test]
fn changed_record_or_duplicate_file_cannot_clear_the_obligation() -> Result<(), String> {
    let (file, record) = baseline_file()?;
    let mut changed = file.clone();
    changed.classification_rationale.push_str(" changed");
    let mut index = CurrentRecords::default();
    index.add_file(0, &changed)?;
    assert_eq!(
        index.locate("source_files", &record, true),
        (MappingState::UnmappedOpen, None)
    );
    assert_eq!(
        index
            .locate_file_anchor(&file.path, &file.sha256)
            .as_deref(),
        Some(record.pointer.as_str()),
    );
    assert!(
        index
            .locate_file_anchor(&file.path, "sha256:other")
            .is_none()
    );
    index.add_file(1, &file)?;
    assert_eq!(
        index.locate("source_files", &record, true),
        (MappingState::UnmappedOpen, None)
    );
    assert!(index.locate_file_anchor(&file.path, &file.sha256).is_none());
    Ok(())
}

#[test]
fn even_an_exact_match_keeps_unresolved_incoming_edges_open() -> Result<(), String> {
    let (mut file, mut record) = baseline_file()?;
    let edge = file
        .incoming_edges
        .first_mut()
        .ok_or("pinned incoming edge missing")?;
    edge.lexical_resolution = Some(LexicalResolutionStatus::Unresolved);
    let value = serde_json::to_value(&file).map_err(|error| error.to_string())?;
    record.record_sha256 = identity::digest(RETAINED_RECORD, &value)?;
    let mut index = CurrentRecords::default();
    index.add_file(0, &file)?;
    assert_eq!(
        index.locate("source_files", &record, true),
        (MappingState::MappedOpen, Some(record.pointer)),
    );
    Ok(())
}

#[test]
fn source_anchor_requires_exactly_one_current_branch() {
    let mut records = CurrentRecords::default();
    records.source_anchors.insert("shared".into(), vec![3]);
    assert_eq!(
        records.locate_source_anchor("shared").as_deref(),
        Some("/branch_catalog/branches/3")
    );
    records.source_anchors.insert("shared".into(), vec![3, 7]);
    assert!(records.locate_source_anchor("shared").is_none());
    assert!(records.locate_source_anchor("missing").is_none());
}
