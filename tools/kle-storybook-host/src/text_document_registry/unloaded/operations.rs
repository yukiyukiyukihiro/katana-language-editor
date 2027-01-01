use super::close::FIXTURE_DOCUMENT_COUNT;
use super::{Capture, Fixture, Path, RecordContent, TestResult, TextTabGroups, group, with_fs};

mod checks;

const FIRST_DOCUMENT_SLOT: usize = 0;
const SECOND_DOCUMENT_SLOT: usize = 1;
const THIRD_DOCUMENT_SLOT: usize = 2;
const FOURTH_DOCUMENT_SLOT: usize = 3;
const LAST_DOCUMENT_SLOT: usize = 4;
const NEW_DOCUMENT_SLOT: usize = 5;
const INSERTED_ACTIVE_OFFSET: usize = 1;
const PINNED_DOCUMENT_SLOT: usize = 3;
const FIRST_ACTIVE_AFTER_PIN_SORT: usize = 1;

#[test]
fn mixed_pin_sort_preserves_all_payloads_raw_active_and_recent_without_loading() -> TestResult {
    with_fs(|root| {
        for active in [None, Some(0), Some(1), Some(3), Some(usize::MAX)] {
            checks::pin(root, active)?;
        }
        Ok(())
    })
}

#[test]
fn mixed_prepare_add_unpins_first_only_and_does_not_materialize_or_sort() -> TestResult {
    with_fs(|root| {
        for active in [None, Some(0), Some(1), Some(usize::MAX)] {
            for id in ["g", "unknown", "demo"] {
                prepare(root, active, id)?;
            }
        }
        Ok(())
    })
}

fn prepare(root: &Path, active: Option<usize>, id: &str) -> TestResult {
    let mut fixture = Fixture::new(root, active)?;
    fixture.registry.records[SECOND_DOCUMENT_SLOT].is_pinned = true;
    let raw = root.join(".").join("b.md");
    duplicate_placeholder(&mut fixture, &raw);
    let before = Capture::new(&fixture.registry);
    let mut groups = TextTabGroups::new(vec![group(
        "g",
        &fixture.paths[SECOND_DOCUMENT_SLOT..LAST_DOCUMENT_SLOT],
    )]);
    let new = root.join("new.md");
    let to_open = groups.prepare_add(
        id,
        vec![raw, fixture.paths[2].clone(), new.clone(), new.clone()],
        &mut fixture.registry,
    );
    assert_eq!(to_open, vec![new.clone(), new]);
    checks::prepared(&fixture, &before, active)?;
    fixture.assert_disk()
}

#[test]
fn mixed_collapse_reorder_and_cleanup_keep_unloaded_and_loaded_payloads() -> TestResult {
    with_fs(|root| {
        for active in [None, Some(0), Some(1)] {
            reorder(root, active)?;
        }
        Ok(())
    })
}

fn reorder(root: &Path, active: Option<usize>) -> TestResult {
    let mut fixture = Fixture::new(root, active)?;
    let before = Capture::new(&fixture.registry);
    let mut groups = TextTabGroups::new(vec![group(
        "g",
        &fixture.paths[SECOND_DOCUMENT_SLOT..LAST_DOCUMENT_SLOT],
    )]);
    let collapsed_active = checks::collapse(&mut fixture, &before, active, &mut groups)?;
    groups.reorder_document(
        &mut fixture.registry,
        FOURTH_DOCUMENT_SLOT,
        FIRST_DOCUMENT_SLOT,
        None,
    )?;
    let moved_active = collapsed_active.map(|index| index + INSERTED_ACTIVE_OFFSET);
    checks::moved(&fixture, &before, moved_active)?;
    cleanup(&mut groups, &fixture)?;
    assert_eq!(
        fixture.registry.active_host().is_some(),
        moved_active.is_some()
    );
    before.queue_unchanged(&fixture.registry);
    fixture.assert_disk()?;
    fixture.assert_external()
}

fn duplicate_placeholder(fixture: &mut Fixture, raw: &Path) {
    fixture
        .registry
        .records
        .push(crate::text_document_registry::Record::new(
            raw.to_owned(),
            RecordContent::Unloaded,
            true,
        ));
}

fn cleanup(groups: &mut TextTabGroups, fixture: &Fixture) -> TestResult {
    groups.cleanup_empty_groups(&fixture.registry);
    assert_eq!(
        groups.groups()[0].members,
        group("g", &fixture.paths[1..4]).members
    );
    Ok(())
}
