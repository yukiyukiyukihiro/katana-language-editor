#[path = "requirement_source_inventory_tests_support.rs"]
mod support;
use super::artifact_model::SourceClosureArtifact;
use super::edge_model::SourceClosureFile;
use super::requirement_source_inventory::RequirementSourceInventoryReport;
use super::root_model::ManifestRoot;
use super::source_requirement_alias_ledger::AliasEntry;
use support::*;
mod sdk_tab_inventory;

const REQUIREMENTS: &str = "## Editor Parity Requirements\n\
| `one` | C/M | `crates/katana-ui/src/views/app_frame/{a,b}.rs`, views/app_frame/** | visible |\n\
| `two` | C/M | external.rs | visible |\n\
### Non-Aggregate Authoring Leaf Catalog\n";

#[test]
fn inventory_expands_references_and_merges_alias_provenance() -> Result<(), String> {
    let report = RequirementSourceInventoryReport::build(
        REQUIREMENTS.as_bytes(),
        &source(&[
            "crates/katana-ui/src/views/app_frame/a.rs",
            "crates/katana-ui/src/views/app_frame/b.rs",
            "crates/katana-ui/src/views/app_frame/c.rs",
        ]),
        &[AliasEntry {
            requirement_id: "one".to_string(),
            short_reference: "legacy.rs".to_string(),
            source_path: "crates/katana-ui/src/views/app_frame/a.rs".to_string(),
        }],
    )?;
    assert_merged_alias_provenance(&report)
}

#[test]
fn inventory_is_order_stable_and_rejects_duplicate_ids() -> Result<(), String> {
    let first = RequirementSourceInventoryReport::build(
        REQUIREMENTS.as_bytes(),
        &source(&[
            "crates/katana-ui/src/views/app_frame/c.rs",
            "crates/katana-ui/src/views/app_frame/a.rs",
            "crates/katana-ui/src/views/app_frame/b.rs",
        ]),
        &[],
    )?;
    let second = RequirementSourceInventoryReport::build(
        REQUIREMENTS.as_bytes(),
        &source(&[
            "crates/katana-ui/src/views/app_frame/b.rs",
            "crates/katana-ui/src/views/app_frame/a.rs",
            "crates/katana-ui/src/views/app_frame/c.rs",
        ]),
        &[],
    )?;
    assert_eq!(first.entries(), second.entries());
    assert_eq!(
        serde_json::to_vec(&first).map_err(|error| error.to_string())?,
        serde_json::to_vec(&second).map_err(|error| error.to_string())?,
    );
    let duplicate = REQUIREMENTS.replace("| `two`", "| `one`");
    assert!(
        RequirementSourceInventoryReport::build(duplicate.as_bytes(), &source(&[]), &[],).is_err()
    );
    Ok(())
}

#[path = "requirement_reference_collision_tests.rs"]
mod reference_collision_tests;

#[test]
fn inventory_retains_unscanned_and_unexpanded_rows() -> Result<(), String> {
    let requirements = "## Editor Parity Requirements\n\
| `missing` | C/M | `app_frame/missing.rs`, views/app_frame/empty/** | visible |\n\
### Non-Aggregate Authoring Leaf Catalog\n";
    let report =
        RequirementSourceInventoryReport::build(requirements.as_bytes(), &source(&[]), &[])?;
    let unresolved = &report.rows[0].unresolved;
    assert!(unresolved.iter().any(|reason| reason.contains("unscanned")));
    assert!(
        unresolved
            .iter()
            .any(|reason| reason.contains("unexpanded"))
    );
    Ok(())
}

#[test]
fn empty_and_implicit_sources_remain_unresolved() -> Result<(), String> {
    let requirements = "## Editor Parity Requirements\n\
| `empty` | C/M | | visible |\n\
| `implicit` | C/M | same fixed source | visible |\n\
### Non-Aggregate Authoring Leaf Catalog\n";
    let report =
        RequirementSourceInventoryReport::build(requirements.as_bytes(), &source(&[]), &[])?;
    assert_eq!(report.rows.len(), 2);
    assert!(report.entries.is_empty());
    assert!(
        report.rows[0]
            .unresolved
            .iter()
            .any(|reason| reason.contains("missing"))
    );
    assert!(
        report.rows[1]
            .unresolved
            .iter()
            .any(|reason| reason.contains("same fixed source"))
    );
    let changed = requirements.replace("same fixed source", "other fixed source");
    let changed = RequirementSourceInventoryReport::build(changed.as_bytes(), &source(&[]), &[])?;
    assert_ne!(report.requirements_sha256, changed.requirements_sha256);
    Ok(())
}

#[test]
fn known_alias_does_not_hide_unknown_reference_in_the_same_row() -> Result<(), String> {
    let requirements = "## Editor Parity Requirements\n\
| `one` | C/M | legacy.rs, unknown.rs | visible |\n\
### Non-Aggregate Authoring Leaf Catalog\n";
    let alias = AliasEntry {
        requirement_id: "one".into(),
        short_reference: "legacy.rs".into(),
        source_path: "crates/katana-ui/src/views/app_frame/a.rs".into(),
    };
    let source = source(&["crates/katana-ui/src/views/app_frame/a.rs"]);
    let report = RequirementSourceInventoryReport::build(
        requirements.as_bytes(),
        &source,
        std::slice::from_ref(&alias),
    )?;
    assert_known_alias_does_not_hide_unknown(requirements, &source, alias, &report)
}

#[test]
fn directory_expansion_rejects_duplicate_sources_and_prefix_lookalikes() -> Result<(), String> {
    let requirements = "## Editor Parity Requirements\n\
| `one` | C/M | views/app_frame/** | visible |\n\
### Non-Aggregate Authoring Leaf Catalog\n";
    let path = "crates/katana-ui/src/views/app_frame/a.rs";
    let report = RequirementSourceInventoryReport::build(
        requirements.as_bytes(),
        &source(&[path, path]),
        &[],
    )?;
    assert_directory_expansion_rejected(&report, "duplicate scanned source");
    let lookalike = "crates/katana-ui/src/views/app_frame-extra/a.rs";
    let report = RequirementSourceInventoryReport::build(
        requirements.as_bytes(),
        &source(&[lookalike]),
        &[],
    )?;
    assert_directory_expansion_rejected(&report, "unexpanded directory");
    Ok(())
}

#[test]
fn malformed_requirement_rows_fail_instead_of_disappearing() {
    for row in ["| `` | C/M | app/editor.rs |", "| `missing` |"] {
        let requirements = format!(
            "## Editor Parity Requirements\n{row}\n### Non-Aggregate Authoring Leaf Catalog\n"
        );
        assert!(
            RequirementSourceInventoryReport::build(requirements.as_bytes(), &source(&[]), &[])
                .is_err()
        );
    }
}
