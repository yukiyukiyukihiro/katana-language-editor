use super::*;

pub(super) fn candidate_start_line(
    fixture: &Fixture,
    candidate: &super::super::super::model::Candidate,
) -> Result<usize, String> {
    let bytes = fixture.sdk.read(&candidate.path)?;
    let prefix = bytes
        .get(..candidate.span.start)
        .ok_or("candidate outside SDK source")?;
    Ok(prefix.iter().filter(|byte| **byte == b'\n').count() + 1)
}

pub(super) fn assert_local_candidates_are_authenticated(
    fixture: &Fixture,
    item: &super::super::super::model::Occurrence,
) -> Result<(), String> {
    for candidate in &item.candidates {
        let sdk = fixture.sdk.read(&candidate.path)?;
        assert_eq!(
            sdk.get(candidate.span.start..candidate.span.end),
            Some(candidate.raw.as_bytes())
        );
        assert_eq!(candidate.file_sha256, sha256_hex(&sdk));
        assert!(!candidate.unresolved.is_empty());
    }
    Ok(())
}
