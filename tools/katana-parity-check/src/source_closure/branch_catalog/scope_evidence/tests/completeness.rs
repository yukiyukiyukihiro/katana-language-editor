use std::path::Path;

use super::test_support::{Fixture, NESTED_PATH, fixture, from_sources, rejects};

fn assert_branch_ids_agree(fixture: &Fixture) {
    assert_eq!(
        fixture
            .catalog
            .branches
            .iter()
            .map(|branch| &branch.branch_id)
            .collect::<Vec<_>>(),
        fixture
            .branches
            .branches
            .iter()
            .map(|branch| &branch.branch_id)
            .collect::<Vec<_>>(),
    );
}

#[test]
fn removing_the_same_node_from_both_catalogs_still_violates_ast_completeness() -> Result<(), String>
{
    let mut changed = fixture()?;
    let unclassified = changed.branches.unclassified_branch_ids.clone();
    let id = changed.branch("outer::nested")?.branch_id.clone();
    let count = changed.branches.branches.len();
    changed
        .branches
        .branches
        .retain(|branch| branch.branch_id != id);
    changed
        .catalog
        .branches
        .retain(|branch| branch.branch_id != id);
    assert_eq!(changed.branches.branches.len(), count - 1);
    assert_branch_ids_agree(&changed);
    assert_eq!(changed.branches.unclassified_branch_ids, unclassified);
    rejects(&changed, "omits or invents authenticated AST sites")
}

#[test]
fn removing_a_files_entire_branch_set_cannot_hide_its_canonical_source() -> Result<(), String> {
    for remove_file in [false, true] {
        let mut changed = fixture()?;
        let unclassified = changed.branches.unclassified_branch_ids.clone();
        changed
            .branches
            .branches
            .retain(|branch| branch.file != NESTED_PATH);
        changed
            .catalog
            .branches
            .retain(|branch| branch.edge.from_file != NESTED_PATH);
        if remove_file {
            changed
                .catalog
                .files
                .retain(|file| file.path != NESTED_PATH);
        }
        assert!(!changed.branches.branches.is_empty());
        assert!(
            changed
                .source
                .files
                .iter()
                .any(|file| file.path == NESTED_PATH)
        );
        assert_branch_ids_agree(&changed);
        assert_eq!(changed.branches.unclassified_branch_ids, unclassified);
        rejects(
            &changed,
            if remove_file {
                "file records"
            } else {
                "omits or invents authenticated AST sites"
            },
        )?;
    }
    Ok(())
}

#[test]
fn canonical_branchless_file_is_required_even_though_it_adds_no_branch() -> Result<(), String> {
    let path = "src/branchless.rs";
    let (mut fixture, _) = from_sources(
        Path::new(env!("CARGO_MANIFEST_DIR")),
        &[
            (path, "const VALUE: u8 = 1; fn helper() {}"),
            ("src/plain.rs", "fn plain() { if true {} }"),
        ],
    )?;
    assert!(fixture.source.files.iter().any(|file| file.path == path));
    assert!(fixture.catalog.files.iter().any(|file| file.path == path));
    assert!(
        fixture
            .branches
            .branches
            .iter()
            .all(|branch| branch.file != path)
    );
    assert!(
        fixture
            .catalog
            .branches
            .iter()
            .all(|branch| branch.edge.from_file != path)
    );
    fixture.validate()?;

    let unclassified = fixture.branches.unclassified_branch_ids.clone();
    fixture.catalog.files.retain(|file| file.path != path);
    assert_branch_ids_agree(&fixture);
    assert_eq!(fixture.branches.unclassified_branch_ids, unclassified);
    rejects(&fixture, "file records")
}
