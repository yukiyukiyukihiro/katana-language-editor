use super::*;
use katana_language_editor::editing::HistoryTimeError;
use kle_storybook_host::HistoryTransitionError;

#[test]
fn failed_initial_time_observation_keeps_direct_owner_and_next_real_input_usable() -> TestResult {
    let mut fixture = Fixture::new()?;
    for time in [f64::NAN, f64::NEG_INFINITY, f64::INFINITY] {
        assert_rejected_without_migration(&fixture, time)?;
    }
    fixture.input(FIRST, vec![egui::Event::Text("a".into())])?;
    fixture.input(RAPID, vec![egui::Event::Text("b".into())])?;
    let actual = fixture.host.state();
    assert_eq!(actual.text, "ab");
    assert_eq!((actual.undo_len, actual.redo_len), (1, 0));
    fixture.original_disk()
}

fn assert_rejected_without_migration(fixture: &Fixture, time: f64) -> TestResult {
    let before = fixture.host.state();
    assert!(matches!(
        fixture
            .host
            .observe_history_before(time, fixture.binding, fixture.initial_ui.clone()),
        Err(HostError::History(HistoryTransitionError::Time(
            HistoryTimeError::InvalidTime
        )))
    ));
    assert_eq!(fixture.host.state(), before);
    assert_eq!(
        fixture
            .host
            .history_next_stable_observation_time(fixture.binding)?,
        None
    );
    fixture.original_disk()
}
