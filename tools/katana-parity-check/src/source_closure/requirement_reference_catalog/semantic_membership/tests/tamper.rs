use serde_json::Value;

use super::super::{model::OpenObligation, validation};
use super::{canonical, expected, prepare};
use crate::capability_manifest::capability_manifest_test_fixtures::FixtureBuilder;

#[test]
fn submitted_root_flags_ledger_registry_baseline_and_open_changes_are_rejected()
-> Result<(), String> {
    let temp = FixtureBuilder::root()?;
    prepare(temp.path())?;
    let diagnostic = expected(temp.path())?;
    let original = serde_json::to_value(&diagnostic).map_err(|error| error.to_string())?;
    for (pointer, replacement) in [
        (
            "/references/root/katana_revision",
            serde_json::json!("another-valid-looking-revision"),
        ),
        (
            "/references/root/katana_tree_fingerprint",
            serde_json::json!("sha256:forged"),
        ),
        ("/passing_claimed", serde_json::json!(true)),
        ("/execution_performed", serde_json::json!(true)),
        (
            "/checker_ledger_sha256",
            serde_json::json!("sha256:recomputed"),
        ),
        ("/registry/typed_identity_captured", serde_json::json!(true)),
        (
            "/retained_baseline/sets/0/records/0/pointer",
            serde_json::json!("/source_closure"),
        ),
        (
            "/retained_baseline/sets/0/records/0/record_sha256",
            serde_json::json!("sha256:recomputed"),
        ),
        ("/open_obligations", serde_json::json!([])),
        (
            "/supplemental_sources/0/canonical_admission",
            serde_json::json!("closed"),
        ),
    ] {
        let mut changed = original.clone();
        *changed
            .pointer_mut(pointer)
            .ok_or("tamper locator missing")? = replacement;
        assert!(
            validation::compare(&canonical(&changed)?, &diagnostic).is_err(),
            "{pointer}"
        );
    }
    let mut unknown = original;
    unknown["submitted_authority"] = serde_json::json!({"reviewed": true});
    assert!(validation::compare(&canonical(&unknown)?, &diagnostic).is_err());
    let mut noncanonical = canonical(&diagnostic)?;
    noncanonical.push(b' ');
    assert!(validation::compare(&noncanonical, &diagnostic).is_err());
    let mut changed = serde_json::to_value(&diagnostic).map_err(|error| error.to_string())?;
    changed["references"]["rows"]
        .as_array_mut()
        .ok_or("rows missing")?
        .reverse();
    assert!(validation::compare(&canonical(&changed)?, &diagnostic).is_err());
    let (row_index, occurrence_index) = diagnostic
        .memberships
        .iter()
        .enumerate()
        .find_map(|(row_index, row)| {
            row.occurrences
                .iter()
                .position(|item| !item.targets.is_empty())
                .map(|index| (row_index, index))
        })
        .ok_or("membership target missing")?;
    let mut changed = serde_json::to_value(&diagnostic).map_err(|error| error.to_string())?;
    changed["memberships"][row_index]["occurrences"][occurrence_index]["targets"][0]["role"] =
        serde_json::json!("external_definition_membership");
    assert!(validation::compare(&canonical(&changed)?, &diagnostic).is_err());
    Ok(())
}

#[test]
fn replace_candidates_order_roles_and_inherited_unresolved_are_not_resolved_by_empty_ledger()
-> Result<(), String> {
    let temp = FixtureBuilder::root()?;
    prepare(temp.path())?;
    let diagnostic = expected(temp.path())?;
    let original = serde_json::to_value(&diagnostic).map_err(|error| error.to_string())?;
    for id in ["replace.current", "replace.all"] {
        let row_index = diagnostic
            .references
            .rows
            .iter()
            .position(|row| row.requirement_id == id)
            .ok_or("replace row missing")?;
        let row = &diagnostic.references.rows[row_index];
        let index = row
            .occurrences
            .iter()
            .position(|item| {
                item.content
                    .ends_with("DocumentEditOps::handle_replace_text")
            })
            .ok_or("replace occurrence missing")?;
        assert_eq!(row.occurrences[index].candidates.len(), 2);
        let membership = &diagnostic.memberships[row_index].occurrences[index];
        assert!(membership.targets.is_empty());
        assert!(
            membership
                .open_obligations
                .contains(&OpenObligation::AmbiguousReference)
        );
        assert!(
            membership
                .open_obligations
                .contains(&OpenObligation::ReviewedSelectionAbsent)
        );
        let pointer = format!("/references/rows/{row_index}/occurrences/{index}");
        for mutation in 0..5 {
            let mut changed = original.clone();
            let occurrence = changed
                .pointer_mut(&pointer)
                .ok_or("replace locator missing")?;
            let candidates = occurrence
                .get_mut("candidates")
                .and_then(Value::as_array_mut)
                .ok_or("replace candidates missing")?;
            match mutation {
                0 => {
                    candidates.remove(0);
                }
                1 => {
                    candidates.push(candidates[0].clone());
                }
                2 => candidates.reverse(),
                3 => candidates[0]["kind"] = serde_json::json!("free_function"),
                _ => candidates[0]["owner_paths"] = serde_json::json!([["OtherModule"]]),
            }
            assert!(validation::compare(&canonical(&changed)?, &diagnostic).is_err());
        }
    }
    assert!(
        diagnostic
            .open_obligations
            .contains(&OpenObligation::TypedExternalIdentityNotCaptured)
    );
    assert!(
        diagnostic
            .open_obligations
            .contains(&OpenObligation::BehaviorAndExecutionNotProven)
    );
    Ok(())
}
