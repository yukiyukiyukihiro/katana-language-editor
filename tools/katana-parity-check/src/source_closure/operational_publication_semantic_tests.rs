use super::super::operational_publication_materialized::{
    MaterializedSnapshot, noncanonical_snapshot_for_test,
};

#[test]
fn precheck_snapshot_rejects_each_source_branch_and_leaf_copy_replacement() -> Result<(), String> {
    let original = noncanonical_snapshot_for_test(b"source", b"branches", b"leaf");
    original.verify_copy(&noncanonical_snapshot_for_test(
        b"source",
        b"branches",
        b"leaf",
    ))?;
    for changed in [
        noncanonical_snapshot_for_test(b"changed", b"branches", b"leaf"),
        noncanonical_snapshot_for_test(b"source", b"changed", b"leaf"),
        noncanonical_snapshot_for_test(b"source", b"branches", b"changed"),
    ] {
        assert!(
            matches!(original.verify_copy(&changed), Err(e) if e.contains("precheck snapshot differs"))
        );
    }
    Ok(())
}

#[test]
fn snapshot_is_only_byte_identity_and_never_an_eligible_proof() -> Result<(), String> {
    let root = std::env::temp_dir().join(format!(
        "kle-stage-b-snapshot-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_nanos()
    ));
    std::fs::create_dir(&root).map_err(|e| e.to_string())?;
    for name in [
        "source-closure.json",
        "branch-catalog.json",
        "leaf-manifest.json",
    ] {
        std::fs::write(root.join(name), b"dummy").map_err(|e| e.to_string())?;
    }
    let snapshot = MaterializedSnapshot::read(&root)?;
    snapshot.verify_copy(&snapshot)?;
    /* WHY: schemaのないbytes一致をCanonical公開の認証と取り違えないよう、snapshotの同一性だけを検査する。 */
    std::fs::remove_dir_all(root).map_err(|e| e.to_string())
}

#[test]
fn precheck_then_staging_swap_then_copy_hash_agreement_still_rejects_final_bytes()
-> Result<(), String> {
    let root = std::env::temp_dir().join(format!(
        "kle-stage-b-copy-race-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_nanos()
    ));
    for changed in [
        "source-closure.json",
        "branch-catalog.json",
        "leaf-manifest.json",
    ] {
        assert_staging_swap_is_rejected(&root, changed)?;
    }
    std::fs::remove_dir_all(root).map_err(|e| e.to_string())
}

fn assert_staging_swap_is_rejected(root: &std::path::Path, changed: &str) -> Result<(), String> {
    use super::super::operational_publication_materialized::{
        copy_verified_materialized_artifacts, precheck_snapshot,
    };
    let staging = root.join(changed).join("staging");
    let publication = root.join(changed).join("publication");
    std::fs::create_dir_all(staging.join("materialized")).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&publication).map_err(|e| e.to_string())?;
    write_materialized_fixture(&staging)?;
    let snapshot = precheck_snapshot(&staging)?;
    std::fs::write(
        staging.join("materialized").join(changed),
        b"changed after precheck",
    )
    .map_err(|e| e.to_string())?;
    /* WHY: copy後のtree同士の一致ではprecheck後の差替えを検出できないため、元snapshotとのbytes結合も検査する。 */
    copy_verified_materialized_artifacts(&staging, &publication)?;
    let copied = MaterializedSnapshot::read(&publication.join("artifacts"))?;
    assert!(
        matches!(snapshot.verify_copy(&copied), Err(e) if e.contains("precheck snapshot differs"))
    );
    Ok(())
}

fn write_materialized_fixture(staging: &std::path::Path) -> Result<(), String> {
    for name in [
        "source-closure.json",
        "branch-catalog.json",
        "leaf-manifest.json",
    ] {
        std::fs::write(staging.join("materialized").join(name), name.as_bytes())
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[test]
fn relocation_uses_only_fixed_verified_input_and_does_not_mutate_original() -> Result<(), String> {
    let fixture = crate::source_closure::generator::operational_fixture("pure-relocation")
        .map_err(|e| e.to_string())?;
    let verified =
        crate::source_closure::operational_loader::SourceClosureInputLoaderVerifier::load(
            &fixture.input_json,
        )?;
    assert_fixed_input_is_immutable(&fixture.input_json, verified.input())?;
    assert_profile_evidence_is_relocated(verified.input())?;
    std::fs::remove_dir_all(fixture.root).map_err(|e| e.to_string())
}

fn assert_fixed_input_is_immutable(
    input_path: &std::path::Path,
    input: &crate::source_closure::operational_input::SourceClosureInput,
) -> Result<(), String> {
    let original = input.canonical_json_bytes()?;
    let canonical = super::canonical_publication_input(input)?;
    let mut altered = input.clone();
    altered.katana_seed_paths = vec![alternate_seed_path(&altered)?];
    assert_ne!(input.identity_fingerprint(), altered.identity_fingerprint());
    std::fs::write(input_path, altered.canonical_json_bytes()?).map_err(|e| e.to_string())?;
    crate::source_closure::operational_loader::SourceClosureInputLoaderVerifier::load(input_path)?;
    let again = super::canonical_publication_input(input)?;
    assert_eq!(
        canonical.canonical_json_bytes()?,
        again.canonical_json_bytes()?
    );
    assert_ne!(
        canonical.canonical_json_bytes()?,
        super::canonical_publication_input(&altered)?.canonical_json_bytes()?
    );
    assert_eq!(original, input.canonical_json_bytes()?);
    Ok(())
}

fn alternate_seed_path(
    input: &crate::source_closure::operational_input::SourceClosureInput,
) -> Result<String, String> {
    input
        .root
        .evidence
        .katana_tree
        .iter()
        .find(|file| !input.katana_seed_paths.contains(&file.source_path))
        .map(|file| file.source_path.clone())
        .ok_or_else(|| "alternate source seed missing".to_string())
}

fn assert_profile_evidence_is_relocated(
    input: &crate::source_closure::operational_input::SourceClosureInput,
) -> Result<(), String> {
    let canonical = super::canonical_publication_input(input)?;
    for (before, after) in input.profile_probes.iter().zip(&canonical.profile_probes) {
        assert_eq!(
            before.source_tree_fingerprint,
            after.source_tree_fingerprint
        );
        assert_eq!(after.fingerprint, after.identity_fingerprint());
        for (old, new) in before.source_tree.iter().zip(&after.source_tree) {
            assert_eq!(new.path, format!("evidence/{}", old.path));
            assert_eq!(new.sha256, old.sha256);
        }
    }
    assert_eq!(
        canonical.root.release_profile_matrix_fingerprint,
        canonical.matrix_fingerprint()
    );
    Ok(())
}
