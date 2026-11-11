use super::test_support::{FixtureMutation, fixture, rejects};
use crate::source_closure::fingerprint::sha256_hex;

#[test]
fn embedded_source_and_its_recomputed_hash_cannot_replace_canonical_file() -> Result<(), String> {
    let cases: [FixtureMutation; 3] = [
        ("source only", |f| {
            f.catalog.files[0].source_utf8.push_str("\n// forged\n")
        }),
        ("hash only", |f| {
            f.catalog.files[0].sha256 = sha256_hex(b"forged")
        }),
        ("source and hash", |f| {
            let file = &mut f.catalog.files[0];
            file.source_utf8.push_str("\n// forged\n");
            file.sha256 = sha256_hex(file.source_utf8.as_bytes());
        }),
    ];
    for (case, mutate) in cases {
        let mut changed = fixture()?;
        mutate(&mut changed);
        rejects(&changed, "embedded source hash mismatch")
            .map_err(|error| format!("{case}: {error}"))?;
    }
    Ok(())
}

#[test]
fn scope_file_set_rejects_missing_extra_duplicate_and_reordered_entries() -> Result<(), String> {
    let cases: [FixtureMutation; 4] = [
        ("missing", |f| {
            f.catalog.files.pop();
        }),
        ("extra", |f| {
            let mut file = f.catalog.files[0].clone();
            file.path = "src/extra.rs".into();
            f.catalog.files.push(file);
        }),
        ("duplicate", |f| {
            f.catalog.files.push(f.catalog.files[0].clone())
        }),
        ("reordered", |f| f.catalog.files.swap(0, 1)),
    ];
    for (case, mutate) in cases {
        let mut changed = fixture()?;
        mutate(&mut changed);
        rejects(&changed, "file records").map_err(|error| format!("{case}: {error}"))?;
    }
    Ok(())
}

#[test]
fn canonical_file_lookup_requires_one_hash_authority_per_referenced_path() -> Result<(), String> {
    for duplicate in [false, true] {
        let mut changed = fixture()?;
        if duplicate {
            changed.source.files.push(changed.source.files[0].clone());
        } else {
            changed.source.files.remove(0);
        }
        changed.bytes = changed.source.publication_bytes()?;
        changed.catalog.source_closure_sha256 = sha256_hex(&changed.bytes);
        rejects(
            &changed,
            if duplicate {
                "canonical file duplicated"
            } else {
                "file records"
            },
        )?;
    }
    Ok(())
}

#[test]
fn unknown_cfg_operator_in_authenticated_source_fails_closed() -> Result<(), String> {
    let mut changed = fixture()?;
    let file = &mut changed.catalog.files[0];
    file.source_utf8 = "#[cfg(unknown_predicate(unix))] fn nested() { if true {} }".into();
    file.sha256 = sha256_hex(file.source_utf8.as_bytes());
    // WHY: 構文検査へ到達するためのsynthetic authorityであり、実在sourceの再認証ではない。
    changed.source.files[0].sha256 = file.sha256.clone();
    changed.bytes = changed.source.publication_bytes()?;
    changed.catalog.source_closure_sha256 = sha256_hex(&changed.bytes);
    rejects(&changed, "unsupported cfg predicate operator")
}
