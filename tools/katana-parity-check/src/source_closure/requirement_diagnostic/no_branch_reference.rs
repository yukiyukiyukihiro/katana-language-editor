use serde::Serialize;
use std::path::Path;

use super::super::fingerprint::sha256_hex;
use super::super::requirement_binding::RequirementBindingUnresolved;
use super::checkout::read_and_verify;
mod entry_inventory;

use entry_inventory::{ENTRIES, EntrySpec, EvidenceRole};

const EVIDENCE_SCHEMA: &str = "no-branch-reference-evidence-v1";

#[derive(Serialize)]
pub(super) struct NoBranchReferenceEvidence {
    schema_version: &'static str,
    diagnostic_only: bool,
    execution_performed: bool,
    passing_claimed: bool,
    entries: Vec<NoBranchReferenceEntry>,
}

#[derive(Serialize)]
struct NoBranchReferenceEntry {
    requirement_id: &'static str,
    unresolved_source_path: &'static str,
    source_path: &'static str,
    role: EvidenceRole,
    symbol: &'static str,
    span_start_line: usize,
    span_end_line: usize,
    source_sha256: String,
    source_excerpt: String,
    source_excerpt_sha256: String,
}

pub(super) fn build_no_branch_reference_evidence(
    root: &Path,
    unresolved: &[RequirementBindingUnresolved],
) -> Result<NoBranchReferenceEvidence, String> {
    let entries = ENTRIES
        .iter()
        .map(|spec| match_reviewed_key(unresolved, spec))
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .flatten()
        .map(|spec| build_entry(root, spec))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(NoBranchReferenceEvidence {
        schema_version: EVIDENCE_SCHEMA,
        diagnostic_only: true,
        execution_performed: false,
        passing_claimed: false,
        entries,
    })
}

fn match_reviewed_key<'a>(
    unresolved: &[RequirementBindingUnresolved],
    expected: &'a EntrySpec,
) -> Result<Option<&'a EntrySpec>, String> {
    let matches = unresolved
        .iter()
        .filter(|actual| {
            actual.requirement_id == expected.requirement_id
                && actual.source_path == expected.unresolved_source_path
        })
        .collect::<Vec<_>>();
    if matches.len() > 1 {
        return Err(format!(
            "duplicate no-branch reference key: {} at {}",
            expected.requirement_id, expected.unresolved_source_path
        ));
    }
    let Some(actual) = matches.first() else {
        return Ok(None);
    };
    if actual.short_reference != expected.short_reference || actual.reason != expected.reason {
        return Err(format!(
            "no-branch reference metadata mismatch: {} at {}",
            expected.requirement_id, expected.unresolved_source_path
        ));
    }
    Ok(Some(expected))
}

fn build_entry(root: &Path, spec: &EntrySpec) -> Result<NoBranchReferenceEntry, String> {
    let source = read_and_verify(root, spec.source_path)?;
    let source_text = std::str::from_utf8(&source)
        .map_err(|error| format!("fixed source is not UTF-8: {}: {error}", spec.source_path))?;
    let lines = source_text.lines().collect::<Vec<_>>();
    let excerpt = lines
        .get(spec.start - 1..spec.end)
        .ok_or_else(|| format!("fixed source span is out of bounds: {}", spec.source_path))?
        .join("\n");
    validate_marker(spec.marker, &excerpt).map_err(|()| {
        format!(
            "fixed source marker mismatch for {} in {}:{}-{}",
            spec.symbol, spec.source_path, spec.start, spec.end
        )
    })?;
    Ok(NoBranchReferenceEntry {
        requirement_id: spec.requirement_id,
        unresolved_source_path: spec.unresolved_source_path,
        source_path: spec.source_path,
        role: spec.role,
        symbol: spec.symbol,
        span_start_line: spec.start,
        span_end_line: spec.end,
        source_sha256: sha256_hex(&source),
        source_excerpt_sha256: sha256_hex(excerpt.as_bytes()),
        source_excerpt: excerpt,
    })
}

fn validate_marker(marker: &str, excerpt: &str) -> Result<(), ()> {
    excerpt.contains(marker).then_some(()).ok_or(())
}

#[cfg(test)]
mod tests {
    use super::{ENTRIES, RequirementBindingUnresolved, match_reviewed_key, validate_marker};

    fn unresolved_entries() -> Vec<RequirementBindingUnresolved> {
        ENTRIES
            .iter()
            .filter(|entry| entry.role != super::EvidenceRole::SharedHostTransport)
            .map(|entry| RequirementBindingUnresolved {
                requirement_id: entry.requirement_id.to_string(),
                short_reference: entry.short_reference.to_string(),
                source_path: entry.unresolved_source_path.to_string(),
                reason: entry.reason.to_string(),
            })
            .collect()
    }

    #[test]
    fn refuses_mismatched_reviewed_key_metadata() {
        let mut unresolved = unresolved_entries();
        unresolved[0].short_reference = "different/reference".to_string();
        assert!(match_reviewed_key(&unresolved, &ENTRIES[0]).is_err());
    }

    #[test]
    fn ignores_unrelated_unresolved_entries() {
        let mut unresolved = unresolved_entries();
        unresolved.push(RequirementBindingUnresolved {
            requirement_id: "unrelated.requirement".to_string(),
            short_reference: "unrelated/source.rs".to_string(),
            source_path: "unrelated/source.rs".to_string(),
            reason: "no branch found in source file".to_string(),
        });
        assert!(match_reviewed_key(&unresolved, &ENTRIES[0]).is_ok());
    }

    #[test]
    fn refuses_duplicate_reviewed_key() {
        let mut unresolved = unresolved_entries();
        unresolved.push(unresolved[0].clone());
        assert!(match_reviewed_key(&unresolved, &ENTRIES[0]).is_err());
    }

    #[test]
    fn refuses_missing_source_marker() {
        let spec = &ENTRIES[0];
        let excerpt = "impl<'a> TabItem<'a> { fn drag(&self) {} }";
        assert!(validate_marker(spec.marker, excerpt).is_err());
    }

    #[test]
    fn replace_requirements_share_host_transport_without_control_claims() {
        let anchors = |requirement| {
            ENTRIES
                .iter()
                .filter(|entry| entry.requirement_id == requirement)
                .filter(|entry| entry.role != super::EvidenceRole::DeclarationTestSupport)
                .map(|entry| (entry.role, entry.source_path, entry.marker))
                .collect::<Vec<_>>()
        };
        let current = anchors("replace.current");
        assert_eq!(current, anchors("replace.all"));
        assert_eq!(current.len(), 2);
        assert!(
            current
                .iter()
                .all(|(role, _, _)| { *role == super::EvidenceRole::SharedHostTransport })
        );
    }
}
