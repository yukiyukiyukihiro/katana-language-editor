use super::{Inputs, pins, sha256_hex, source};
use crate::source_closure::artifact_model::SourceClosureArtifact;
use std::cell::Cell;

pub(super) fn verify(input: &Inputs, raw: &[(&str, &str, &str)]) -> Result<(), String> {
    let required = required_with_core(input)?;
    let read_calls = Cell::new(0);
    assert_missing_core(&required, raw, &read_calls)?;
    assert_supplied_core(input, &required, raw, &read_calls)?;
    assert_wrong_core_hashes(&required, raw, input, &read_calls)?;
    assert_eq!(read_calls.get(), 0);
    Ok(())
}

fn required_with_core(input: &Inputs) -> Result<SourceClosureArtifact, String> {
    let mut required = input.source_closure.clone();
    let mut member = required.files.first().ok_or("no captured files")?.clone();
    member.path = pins::CORE_DOCUMENT.into();
    member.sha256 = pins::CORE_DOCUMENT_SHA.into();
    required.files.push(member);
    Ok(required)
}

fn assert_missing_core(
    required: &SourceClosureArtifact,
    raw: &[(&str, &str, &str)],
    read_calls: &Cell<usize>,
) -> Result<(), String> {
    let missing = source::verify_core(required, raw, |path| {
        read_calls.set(read_calls.get() + 1);
        Err(format!("unexpected SDK read: {path}"))
    })
    .err()
    .ok_or("missing core repaired")?;
    assert!(missing.contains("reviewed source is missing"), "{missing}");
    Ok(())
}

fn assert_supplied_core(
    input: &Inputs,
    required: &SourceClosureArtifact,
    raw: &[(&str, &str, &str)],
    read_calls: &Cell<usize>,
) -> Result<(), String> {
    let mut supplied = raw.to_vec();
    supplied.push((pins::CORE_DOCUMENT, pins::CORE_DOCUMENT_SHA, &input.core));
    source::verify_core(required, &supplied, |path| {
        read_calls.set(read_calls.get() + 1);
        Err(format!("unexpected SDK read: {path}"))
    })?;
    assert!(
        source::verify_core(&input.source_closure, &supplied, |path| {
            read_calls.set(read_calls.get() + 1);
            Err(format!("unexpected SDK read: {path}"))
        })
        .is_err()
    );
    supplied.push((pins::CORE_DOCUMENT, pins::CORE_DOCUMENT_SHA, &input.core));
    assert!(
        source::verify_core(required, &supplied, |path| {
            read_calls.set(read_calls.get() + 1);
            Err(format!("unexpected SDK read: {path}"))
        })
        .is_err()
    );
    Ok(())
}

fn assert_wrong_core_hashes(
    required: &SourceClosureArtifact,
    raw: &[(&str, &str, &str)],
    input: &Inputs,
    read_calls: &Cell<usize>,
) -> Result<(), String> {
    let wrong = input
        .core
        .replace("self.is_dirty = true;", "self.is_dirty = false;");
    let recalculated = sha256_hex(wrong.as_bytes());
    let mut supplied = raw.to_vec();
    supplied.push((pins::CORE_DOCUMENT, pins::CORE_DOCUMENT_SHA, &wrong));
    for sha in [pins::CORE_DOCUMENT_SHA, recalculated.as_str()] {
        *supplied.last_mut().ok_or("core tuple missing")? = (pins::CORE_DOCUMENT, sha, &wrong);
        assert!(
            source::verify_core(required, &supplied, |path| {
                read_calls.set(read_calls.get() + 1);
                Err(format!("unexpected SDK read: {path}"))
            })
            .is_err()
        );
    }
    Ok(())
}
