#[test]
fn parsed_rust_fixture_produces_real_binding_facts_and_unbound_branch()
-> Result<(), Box<dyn std::error::Error>> {
    super::source_binding_helpers::assert_parsed_fixture_binding()
}

#[test]
fn duplicate_unbound_branch_ids_fail_before_reverse_join() -> Result<(), Box<dyn std::error::Error>>
{
    let manifest_root = root("revision");
    let source_artifact = source(&manifest_root, &[]);
    let mut catalog = branch(
        &manifest_root,
        "crates/katana-ui/src/other.rs",
        "branch:one",
    );
    catalog.branches[0].file = "crates/katana-ui/src/other.rs".into();
    catalog.branches.push(catalog.branches[0].clone());
    assert!(matches!(
        RequirementBindingResult::build(&[], &source_artifact, &catalog),
        Err(error) if error.contains("duplicate branch id")
    ));
    Ok(())
}

#[test]
fn source_and_branch_changes_change_fingerprint() -> Result<(), Box<dyn std::error::Error>> {
    super::source_binding_fingerprint_helpers::assert_fingerprint_changes()
}

#[test]
fn input_order_and_json_bytes_are_deterministic() -> Result<(), Box<dyn std::error::Error>> {
    let manifest_root = root("revision");
    let entries = [
        entry("editor.two", "crates/katana-ui/src/editor.rs"),
        entry("editor.one", "crates/katana-ui/src/editor.rs"),
    ];
    let source_artifact = source(
        &manifest_root,
        &[("crates/katana-ui/src/editor.rs", "sha256:file")],
    );
    let mut catalog = branch(
        &manifest_root,
        "crates/katana-ui/src/editor.rs",
        "branch:one",
    );
    catalog.branches.push(BranchRecord {
        branch_id: "branch:two".into(),
        ..catalog.branches[0].clone()
    });
    let first = RequirementBindingResult::build(&entries, &source_artifact, &catalog)?;
    let reversed_entries = [entries[1].clone(), entries[0].clone()];
    let mut reversed_catalog = catalog.clone();
    reversed_catalog.branches.reverse();
    let second =
        RequirementBindingResult::build(&reversed_entries, &source_artifact, &reversed_catalog)?;
    assert_eq!(first.fingerprint, second.fingerprint);
    assert_eq!(serde_json::to_vec(&first)?, serde_json::to_vec(&second)?);
    Ok(())
}

#[test]
fn unbound_branch_facts_change_fingerprint() -> Result<(), Box<dyn std::error::Error>> {
    super::source_binding_fingerprint_helpers::assert_unbound_branch_fingerprint_changes()
}
use super::super::super::artifact_model::BranchRecord;
use super::super::super::requirement_binding::RequirementBindingResult;
use super::support::{branch, entry, root, source};
