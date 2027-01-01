use std::path::Path;

use super::test_support::from_sources;
use crate::source_closure::branch_catalog::cfg_scope::CfgScopeIndex;

fn verifies_one_expression_cfg_with_inherited_os_profiles(text: &str) -> Result<(), String> {
    let (fixture, state) = from_sources(
        Path::new(env!("CARGO_MANIFEST_DIR")),
        &[("src/expression.rs", text)],
    )?;
    assert_eq!(
        state.edges.iter().filter(|edge| edge.kind == "cfg").count(),
        1
    );
    assert_eq!(
        fixture
            .catalog
            .branches
            .iter()
            .filter(|branch| branch.edge.kind == "cfg")
            .count(),
        1
    );
    assert_eq!(
        fixture
            .branches
            .branches
            .iter()
            .filter(|branch| branch.kind == "cfg")
            .count(),
        1
    );
    let scopes = CfgScopeIndex::parse(text)?;
    assert_eq!(
        scopes
            .source_sites()
            .iter()
            .filter(|site| site.kind == "cfg")
            .count(),
        1
    );
    assert_eq!(fixture.branches.branches.len(), 3);
    for branch in &fixture.branches.branches {
        assert_eq!(branch.active_profile_ids, ["macos-latest", "ubuntu-latest"]);
        assert_eq!(branch.inactive_profile_predicates.len(), 1);
        let inactive = &branch.inactive_profile_predicates[0];
        assert_eq!(inactive.profile_id, "windows-latest");
        assert_eq!(inactive.predicate, "unix");
    }
    fixture.validate()
}

#[test]
fn if_expression_cfg_is_collected_once_and_inherited_by_its_child_branch() -> Result<(), String> {
    verifies_one_expression_cfg_with_inherited_os_profiles("fn f() { #[cfg(unix)] if true {} }")
}

#[test]
fn vec_recovered_if_expression_cfg_preserves_original_sites_and_os_guards() -> Result<(), String> {
    verifies_one_expression_cfg_with_inherited_os_profiles(
        "fn f() { let _ = vec![#[cfg(unix)] if true {}]; }",
    )
}
