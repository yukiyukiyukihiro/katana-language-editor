use super::*;

pub(super) fn source(paths: &[&str]) -> SourceClosureArtifact {
    SourceClosureArtifact {
        root: ManifestRoot {
            schema_version: "1".to_string(),
            katana_revision: "rev".to_string(),
            katana_tree_fingerprint: "tree".to_string(),
            katana_external_ui_fingerprint: "external".to_string(),
            user_mandated_extensions_fingerprint: "extensions".to_string(),
            source_universe_fingerprint: "universe".to_string(),
            requirement_source_aliases_fingerprint: "aliases".to_string(),
            kle_tree_fingerprint: "kle".to_string(),
            kuc_tree_fingerprint: "kuc".to_string(),
            release_profile_matrix_fingerprint: "matrix".to_string(),
            generator_fingerprint: "generator".to_string(),
            generated_at_utc: "now".to_string(),
            static_leaf_count: None,
            expected_leaf_ids: None,
        },
        profiles: vec![],
        files: source_files(paths),
        external_ui_semantic_dependencies: vec![],
        unresolved_edges: vec![],
        source_derived_native_target: None,
        context_menu_target_manifest: None,
    }
}
pub(super) fn source_files(paths: &[&str]) -> Vec<SourceClosureFile> {
    paths
        .iter()
        .map(|path| SourceClosureFile {
            path: (*path).to_string(),
            sha256: crate::source_closure::fingerprint::sha256_hex(fixture_bytes(path)),
            incoming_edges: vec![],
            classification: "source".to_string(),
            classification_rationale: "fixture".to_string(),
        })
        .collect()
}
pub(super) fn fixture_bytes(path: &str) -> &'static [u8] {
    let bytes: &'static [u8] = match path.rsplit('/').next() {
        Some("a.rs") => b"fn a() { let _value = 1; }",
        Some("b.rs") => b"fn b() { let _value = 2; }",
        Some("c.rs") => b"fn c() { let _value = 3; }",
        _ => b"fn source() {}",
    };
    assert!(
        std::str::from_utf8(bytes)
            .ok()
            .and_then(|text| syn::parse_file(text).ok())
            .is_some()
    );
    bytes
}
pub(super) fn assert_merged_alias_provenance(
    report: &RequirementSourceInventoryReport,
) -> Result<(), String> {
    assert_eq!(report.entries().len(), 3);
    assert_eq!(report.rows[0].references.len(), 6);
    assert!(
        report.rows[1]
            .unresolved
            .iter()
            .any(|reason| reason.contains("unknown source reference"))
    );
    assert_eq!(report.rows[0].requirement_id, "one");
    let entry = report
        .entries
        .iter()
        .find(|entry| entry.source_path.ends_with("/a.rs"))
        .ok_or("missing a.rs inventory entry")?;
    assert!(entry.provenance.contains(&"legacy.rs".to_string()));
    assert!(
        entry
            .provenance
            .contains(&"crates/katana-ui/src/views/app_frame/a.rs".to_string())
    );
    assert!(
        entry
            .provenance
            .contains(&"crates/katana-ui/src/views/app_frame/**".to_string())
    );
    Ok(())
}
pub(super) fn assert_known_alias_does_not_hide_unknown(
    requirements: &str,
    source: &SourceClosureArtifact,
    alias: AliasEntry,
    report: &RequirementSourceInventoryReport,
) -> Result<(), String> {
    assert_eq!(report.entries.len(), 1);
    assert_eq!(
        report.rows[0].unresolved,
        vec!["unknown source reference: unknown.rs"]
    );
    let mut foreign = alias.clone();
    foreign.requirement_id = "absent".into();
    assert!(
        RequirementSourceInventoryReport::build(requirements.as_bytes(), source, &[foreign])
            .is_err()
    );
    assert!(
        RequirementSourceInventoryReport::build(
            requirements.as_bytes(),
            source,
            &[alias.clone(), alias]
        )
        .is_err()
    );
    Ok(())
}
pub(super) fn assert_directory_expansion_rejected(
    report: &RequirementSourceInventoryReport,
    expected: &str,
) {
    assert!(report.entries.is_empty());
    assert!(
        report.rows[0]
            .unresolved
            .iter()
            .any(|reason| reason.contains(expected))
    );
}
