#[test]
fn binds_sha_span_root_and_keeps_unbound_branches() -> Result<(), Box<dyn std::error::Error>> {
    super::binding_validation_helpers::verify_bound_unbound_branch_contract()
}

#[test]
fn missing_duplicate_and_branchless_files_are_unresolved() -> Result<(), Box<dyn std::error::Error>>
{
    let manifest_root = root("revision");
    let source_artifact = source(
        &manifest_root,
        &[
            ("crates/katana-ui/src/duplicate.rs", "sha256:a"),
            ("crates/katana-ui/src/duplicate.rs", "sha256:b"),
            ("crates/katana-ui/src/no_branch.rs", "sha256:c"),
        ],
    );
    let catalog = branch(
        &manifest_root,
        "crates/katana-ui/src/other.rs",
        "branch:other",
    );
    let entries = vec![
        entry("missing", "crates/katana-ui/src/missing.rs"),
        entry("duplicate", "crates/katana-ui/src/duplicate.rs"),
        entry("branchless", "crates/katana-ui/src/no_branch.rs"),
    ];
    let result = RequirementBindingResult::build(&entries, &source_artifact, &catalog)?;
    super::binding_validation_helpers::assert_unresolved_sources(&result);
    Ok(())
}

#[test]
fn duplicate_source_key_fails_closed() -> Result<(), Box<dyn std::error::Error>> {
    let manifest_root = root("revision");
    let source_artifact = source(
        &manifest_root,
        &[("crates/katana-ui/src/editor.rs", "sha256:file")],
    );
    let catalog = branch(
        &manifest_root,
        "crates/katana-ui/src/editor.rs",
        "branch:one",
    );
    let duplicate = vec![
        entry("editor.one", "crates/katana-ui/src/editor.rs"),
        entry("editor.one", "crates/katana-ui/src/editor.rs"),
    ];
    assert!(matches!(
        RequirementBindingResult::build(&duplicate, &source_artifact, &catalog),
        Err(error) if error.contains("duplicate requirement source key")
    ));
    Ok(())
}

#[test]
fn every_manifest_root_field_must_match() -> Result<(), Box<dyn std::error::Error>> {
    let manifest_root = root("revision");
    let source_artifact = source(
        &manifest_root,
        &[("crates/katana-ui/src/editor.rs", "sha256:file")],
    );
    super::binding_validation_helpers::assert_every_root_field(&manifest_root, &source_artifact);
    Ok(())
}

#[test]
fn verified_wrapper_rejects_same_foreign_root_before_alias_join()
-> Result<(), Box<dyn std::error::Error>> {
    let foreign_root = root("foreign-revision");
    let source_artifact = source(&foreign_root, &[]);
    let branches = BranchCatalogArtifact {
        root: foreign_root,
        branches: Vec::new(),
        unclassified_branch_ids: Vec::new(),
    };
    assert!(matches!(
        RequirementSourceAliasLedger::bind_verified_requirements(&source_artifact, &branches),
        Err(error) if error.contains("foreign KatanA revision")
    ));
    Ok(())
}

#[test]
fn verified_wrapper_requires_checked_in_alias_and_universe_fingerprints()
-> Result<(), Box<dyn std::error::Error>> {
    for (field, error_fragment) in [
        ("alias", "foreign alias ledger fingerprint"),
        ("universe", "foreign source universe fingerprint"),
    ] {
        let mut mismatched_root = root(FIXED_KATANA_REVISION);
        mismatched_root.requirement_source_aliases_fingerprint =
            sha256_hex(ALIAS_LEDGER.as_bytes());
        mismatched_root.source_universe_fingerprint = sha256_hex(SOURCE_UNIVERSE.as_bytes());
        if field == "alias" {
            mismatched_root.requirement_source_aliases_fingerprint = "foreign-alias".into();
        } else {
            mismatched_root.source_universe_fingerprint = "foreign-universe".into();
        }
        let source_artifact = source(&mismatched_root, &[]);
        let branches = BranchCatalogArtifact {
            root: mismatched_root,
            branches: Vec::new(),
            unclassified_branch_ids: Vec::new(),
        };
        assert!(matches!(
            RequirementSourceAliasLedger::bind_verified_requirements(&source_artifact, &branches),
            Err(error) if error.contains(error_fragment)
        ));
    }
    assert!(!ALIAS_LEDGER.is_empty());
    assert!(!SOURCE_UNIVERSE.is_empty());
    Ok(())
}
use super::super::super::artifact_model::BranchCatalogArtifact;
use super::super::super::operational_input::FIXED_KATANA_REVISION;
use super::super::super::requirement_binding::RequirementBindingResult;
use super::super::super::source_requirement_alias_ledger::{
    ALIAS_LEDGER, RequirementSourceAliasLedger, SOURCE_UNIVERSE,
};
use super::support::{branch, entry, root, source};
use crate::source_closure::fingerprint::sha256_hex;
