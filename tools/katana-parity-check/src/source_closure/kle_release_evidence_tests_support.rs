use super::*;

pub(super) fn evidence(fixture: &FixtureDirectory) -> Result<KleReleaseEvidence, String> {
    write_evidence_fixture_files(fixture)?;
    let profiles = evidence_profiles();
    let root = sha256_hex(b"root");
    let records = evidence_records(&profiles, &root);
    Ok(KleReleaseEvidence {
        schema_version: "1".to_string(),
        run_id: "run".to_string(),
        source_closure_root_sha256: root,
        release_profile_matrix_fingerprint: "matrix".to_string(),
        profiles,
        records,
    })
}
pub(super) fn write_evidence_fixture_files(fixture: &FixtureDirectory) -> Result<(), String> {
    for directory in ["trace", "media"] {
        let path = fixture.path().join(directory);
        if !path.is_dir() {
            fs::create_dir(&path).map_err(|error| error.to_string())?;
        }
    }
    for (path, bytes) in [
        ("trace/before", b"before".as_slice()),
        ("trace/after", b"after".as_slice()),
        ("media/before", b"before".as_slice()),
        ("media/after", b"after".as_slice()),
    ] {
        fs::write(fixture.path().join(path), bytes).map_err(|error| error.to_string())?;
    }
    Ok(())
}
pub(super) fn evidence_profiles() -> Vec<ReleaseProfile> {
    CANONICAL_PROFILE_IDS
        .into_iter()
        .map(|profile_id| ReleaseProfile {
            profile_id: profile_id.to_string(),
            profile_fingerprint: format!("fingerprint-{profile_id}"),
        })
        .collect()
}
pub(super) fn evidence_records(profiles: &[ReleaseProfile], root: &str) -> Vec<LeafEvidenceRecord> {
    profiles
        .iter()
        .map(|profile| LeafEvidenceRecord {
            run_id: "run".to_string(),
            source_closure_root_sha256: root.to_string(),
            leaf_id: "leaf".to_string(),
            profile_id: profile.profile_id.clone(),
            profile_fingerprint: profile.profile_fingerprint.clone(),
            stage_id: "leaf-stage".to_string(),
            opaque_trace: pair("trace/before", "trace/after"),
            media: pair("media/before", "media/after"),
            outcome: OpaqueTransitOutcome::SingleForwardedBatch { receipt: receipt() },
        })
        .collect()
}
pub(super) fn bindings(evidence: &KleReleaseEvidence) -> BTreeSet<(String, String, String)> {
    evidence
        .records
        .iter()
        .map(|record| {
            (
                record.leaf_id.clone(),
                record.stage_id.clone(),
                record.profile_id.clone(),
            )
        })
        .collect()
}
pub(super) fn profile_fingerprints(
    evidence: &KleReleaseEvidence,
) -> std::collections::BTreeMap<String, String> {
    evidence
        .profiles
        .iter()
        .map(|profile| {
            (
                profile.profile_id.clone(),
                profile.profile_fingerprint.clone(),
            )
        })
        .collect()
}
pub(super) fn pair(before: &str, after: &str) -> BeforeAfterFiles {
    BeforeAfterFiles {
        before: EvidenceFile {
            relative_path: before.to_string(),
            sha256: sha256_hex(before.rsplit('/').next().unwrap_or_default().as_bytes()),
        },
        after: EvidenceFile {
            relative_path: after.to_string(),
            sha256: sha256_hex(after.rsplit('/').next().unwrap_or_default().as_bytes()),
        },
    }
}
pub(super) fn receipt() -> PublicKucReceipt {
    PublicKucReceipt {
        root_identity: "root".to_string(),
        presentation_revision: 1,
        state_revision: 1,
        record_hash: "record".to_string(),
        paint_plan_hash: "paint".to_string(),
        accessibility_snapshot_hash: "accesskit".to_string(),
        correlation_fingerprint: "correlation".to_string(),
        event_batch_fingerprint: "events".to_string(),
        event_cardinality: 1,
        consumed_once: true,
    }
}
pub(super) fn empty_receipt() -> PublicKucReceipt {
    PublicKucReceipt {
        event_cardinality: 0,
        ..receipt()
    }
}
pub(super) fn failure(result: Result<(), String>, needle: &str) -> Result<(), String> {
    match result {
        Err(value) if value.contains(needle) => Ok(()),
        Err(value) => Err(format!("expected {needle}, got {value}")),
        Ok(()) => Err(format!("expected {needle}")),
    }
}
