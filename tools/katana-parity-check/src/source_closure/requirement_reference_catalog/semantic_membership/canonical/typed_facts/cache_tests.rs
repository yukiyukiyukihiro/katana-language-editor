use super::{FileIdentity, ValidationContext, authenticated_facts, build_source_index, identity};
use std::sync::Arc;

const SOURCE: &str = "fn actual() {}";

fn file(path: &str, sha256: &str) -> FileIdentity {
    FileIdentity {
        path: path.into(),
        sha256: sha256.into(),
    }
}

#[test]
fn warm_source_index_rechecks_each_current_path_and_hash() -> Result<(), String> {
    let context = ValidationContext::new()?;
    let original = file("first.rs", "first-hash");
    let initial = build_source_index(&[("first.rs", "first-hash", SOURCE)], &context)?;
    let facts = authenticated_facts(&initial, &original)?;
    assert!(!facts.is_empty());
    let expected = identity::canonical(&facts)?;
    let moved = build_source_index(&[("second.rs", "next-hash", SOURCE)], &context)?;
    let current = file("second.rs", "next-hash");
    assert_eq!(
        identity::canonical(&authenticated_facts(&moved, &current)?)?,
        expected
    );
    assert!(Arc::ptr_eq(&initial["first.rs"].1, &moved["second.rs"].1));
    assert_eq!(
        authenticated_facts(&moved, &original).err().as_deref(),
        Some("typed fact source missing: first.rs")
    );
    let changed = file("second.rs", "first-hash");
    assert_eq!(
        authenticated_facts(&moved, &changed).err().as_deref(),
        Some("typed fact source SHA differs: second.rs")
    );
    Ok(())
}

#[test]
fn same_declared_identity_does_not_reuse_changed_bytes() -> Result<(), String> {
    let context = ValidationContext::new()?;
    let file = FileIdentity {
        path: "same.rs".into(),
        sha256: "declared-hash".into(),
    };
    let initial = build_source_index(&[("same.rs", "declared-hash", SOURCE)], &context)?;
    assert!(!authenticated_facts(&initial, &file)?.is_empty());
    let changed = SOURCE.replacen("actual", "mutant", 1);
    assert_ne!(SOURCE, changed);
    assert_eq!(SOURCE.len(), changed.len());
    let next = build_source_index(&[("same.rs", "declared-hash", &changed)], &context)?;
    assert_ne!(
        identity::canonical(&authenticated_facts(&initial, &file)?)?,
        identity::canonical(&authenticated_facts(&next, &file)?)?
    );
    let restored = build_source_index(&[("same.rs", "declared-hash", SOURCE)], &context)?;
    assert!(Arc::ptr_eq(&initial["same.rs"].1, &restored["same.rs"].1));
    Ok(())
}

#[test]
fn warm_index_still_parses_unreferenced_invalid_source() -> Result<(), String> {
    let context = ValidationContext::new()?;
    let positive = [
        ("referenced.rs", "hash", SOURCE),
        ("unreferenced.rs", "other", SOURCE),
    ];
    let baseline = build_source_index(&positive, &context)?;
    assert_eq!(baseline.len(), positive.len());
    let invalid = "fn {";
    let expected = super::typed_context::collect(invalid)
        .err()
        .ok_or("invalid fixture parsed")?;
    let changed = [
        ("referenced.rs", "hash", SOURCE),
        ("unreferenced.rs", "other", invalid),
    ];
    assert_ne!(positive, changed);
    assert_eq!(build_source_index(&changed, &context).err(), Some(expected));
    assert_eq!(
        build_source_index(&positive, &context)?.len(),
        positive.len()
    );
    Ok(())
}
