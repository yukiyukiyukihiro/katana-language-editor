use super::*;
use fixture::Fixture;

#[test]
fn component_noop_preserves_the_genuine_current_observation_and_counts() -> TestResult {
    let mut fixture = Fixture::new()?;
    let initial = fixture.initial.clone();
    let noop = EditTransaction::new(&initial, initial.text(), initial.selection())?;
    assert_eq!(
        fixture.history.apply(&initial, fixture.binding, noop)?,
        initial
    );
    assert_eq!(fixture.history.undo_len(&initial, fixture.binding)?, 0);
    assert_eq!(fixture.history.redo_len(&initial, fixture.binding)?, 0);
    assert_eq!(
        fixture
            .history
            .next_stable_observation_time(&initial, fixture.binding)?,
        None
    );
    Ok(())
}
