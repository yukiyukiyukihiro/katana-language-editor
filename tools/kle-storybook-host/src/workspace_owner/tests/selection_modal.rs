use super::{TestResult, fixture::Fixture};
use crate::{DocumentSelectionOutcome, SelectionIntent};

#[test]
fn foreground_selection_closes_global_search_for_reuse_reselect_and_load_failure() -> TestResult {
    for index in [0, 2, 1] {
        let mut fixture = Fixture::new(Some(0), false)?;
        fixture.owner.set_search_modal_open(true)?.binding_epoch?;
        let disk = fixture.disk()?;
        let selected = fixture
            .owner
            .select_document(&fixture.paths[index], SelectionIntent::Foreground)?;
        selected.binding_epoch?;
        if index == 1 {
            assert!(matches!(
                selected.outcome.outcome,
                DocumentSelectionOutcome::RetainedUnloaded(_)
            ));
        } else {
            assert!(matches!(
                selected.outcome.outcome,
                DocumentSelectionOutcome::ReusedText
            ));
        }
        assert!(!fixture.owner.view().search_modal_open);
        assert_eq!(fixture.disk()?, disk);
        for original in &fixture.originals {
            original.unchanged()?;
        }
    }
    Ok(())
}

#[test]
fn background_existing_selection_keeps_global_search_open() -> TestResult {
    let mut fixture = Fixture::new(Some(0), false)?;
    fixture.owner.set_search_modal_open(true)?.binding_epoch?;
    let disk = fixture.disk()?;
    let epoch = fixture.epoch()?;
    let report = fixture
        .owner
        .select_document(&fixture.paths[2], SelectionIntent::Background)?;
    assert_eq!(report.binding_epoch?, epoch);
    assert!(matches!(
        report.outcome.outcome,
        DocumentSelectionOutcome::BackgroundExisting
    ));
    assert!(fixture.owner.view().search_modal_open);
    assert_eq!(fixture.owner.view().raw_active_index, Some(0));
    assert_eq!(fixture.disk()?, disk);
    fixture.unchanged_hosts()
}
