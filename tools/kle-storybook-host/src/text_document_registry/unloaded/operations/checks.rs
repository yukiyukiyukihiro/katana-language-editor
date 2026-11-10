use super::{
    Capture, FIRST_ACTIVE_AFTER_PIN_SORT, FIRST_DOCUMENT_SLOT, FIXTURE_DOCUMENT_COUNT,
    FOURTH_DOCUMENT_SLOT, Fixture, LAST_DOCUMENT_SLOT, NEW_DOCUMENT_SLOT, PINNED_DOCUMENT_SLOT,
    Path, RecordContent, SECOND_DOCUMENT_SLOT, THIRD_DOCUMENT_SLOT, TestResult, TextTabGroups,
};

pub(super) fn pin(root: &Path, active: Option<usize>) -> TestResult {
    let mut fixture = Fixture::new(root, active)?;
    let before = Capture::new(&fixture.registry);
    assert_eq!(
        fixture.registry.toggle_pin(PINNED_DOCUMENT_SLOT),
        Some(true)
    );
    let expected = match active {
        Some(FIRST_DOCUMENT_SLOT) => Some(FIRST_ACTIVE_AFTER_PIN_SORT),
        Some(SECOND_DOCUMENT_SLOT) => Some(THIRD_DOCUMENT_SLOT),
        Some(PINNED_DOCUMENT_SLOT) => Some(FIRST_DOCUMENT_SLOT),
        None => None,
        Some(value) => Some(value),
    };
    before.layout(
        &fixture.registry,
        &[
            FOURTH_DOCUMENT_SLOT,
            FIRST_DOCUMENT_SLOT,
            SECOND_DOCUMENT_SLOT,
            THIRD_DOCUMENT_SLOT,
            LAST_DOCUMENT_SLOT,
        ],
        &[true, false, false, false, false],
        expected,
    )?;
    before.queue_unchanged(&fixture.registry);
    fixture.assert_disk()?;
    Ok(())
}

pub(super) fn prepared(fixture: &Fixture, before: &Capture, active: Option<usize>) -> TestResult {
    before.layout(
        &fixture.registry,
        &[
            FIRST_DOCUMENT_SLOT,
            SECOND_DOCUMENT_SLOT,
            THIRD_DOCUMENT_SLOT,
            FOURTH_DOCUMENT_SLOT,
            LAST_DOCUMENT_SLOT,
            NEW_DOCUMENT_SLOT,
        ],
        &[false, false, false, false, false, true],
        active,
    )?;
    before.queue_unchanged(&fixture.registry);
    assert!(matches!(
        fixture.registry.records[1].content,
        RecordContent::Unloaded
    ));
    Ok(())
}

pub(super) fn collapse(
    fixture: &mut Fixture,
    before: &Capture,
    active: Option<usize>,
    groups: &mut TextTabGroups,
) -> TestResult<Option<usize>> {
    groups.toggle_collapse("g", &mut fixture.registry);
    let collapsed_active = if active == Some(SECOND_DOCUMENT_SLOT) {
        Some(FIRST_DOCUMENT_SLOT)
    } else {
        active
    };
    before.layout(
        &fixture.registry,
        &[
            FIRST_DOCUMENT_SLOT,
            SECOND_DOCUMENT_SLOT,
            THIRD_DOCUMENT_SLOT,
            FOURTH_DOCUMENT_SLOT,
            LAST_DOCUMENT_SLOT,
        ],
        &[false; FIXTURE_DOCUMENT_COUNT],
        collapsed_active,
    )?;
    assert!(groups.groups()[0].collapsed);
    Ok(collapsed_active)
}

pub(super) fn moved(
    fixture: &Fixture,
    before: &Capture,
    moved_active: Option<usize>,
) -> TestResult {
    before.layout(
        &fixture.registry,
        &[
            FOURTH_DOCUMENT_SLOT,
            FIRST_DOCUMENT_SLOT,
            SECOND_DOCUMENT_SLOT,
            THIRD_DOCUMENT_SLOT,
            LAST_DOCUMENT_SLOT,
        ],
        &[false; FIXTURE_DOCUMENT_COUNT],
        moved_active,
    )
}
