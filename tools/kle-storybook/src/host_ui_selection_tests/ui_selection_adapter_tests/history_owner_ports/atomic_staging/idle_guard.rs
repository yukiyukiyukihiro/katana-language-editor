#![cfg(test)]

use super::*;

#[test]
fn focused_empty_frame_before_stable_deadline_is_not_an_idle_proof() -> TestResult {
    assert_empty_frame_is_not_an_idle_proof(FIRST + 0.1, false)
}

#[test]
fn focused_empty_frame_after_stable_deadline_is_not_an_idle_proof() -> TestResult {
    assert_empty_frame_is_not_an_idle_proof(FIRST + 3.0, true)
}

fn assert_empty_frame_is_not_an_idle_proof(time: f64, after_deadline: bool) -> TestResult {
    let mut fixture = typed_fixture()?;
    let before = fixture.host.state();
    let deadline = fixture
        .host
        .history_next_stable_observation_time(fixture.binding)?;
    let actual_deadline = deadline.ok_or("missing actual history stable deadline")?;
    assert_eq!(time > actual_deadline, after_deadline);
    let capture = capture_empty(&mut fixture, time)?;
    assert_eq!(fixture.host.state(), before);
    assert!(matches!(
        capture.consume(),
        Err(kle_storybook_host::ObservedFrameError::NoEffect)
    ));
    assert_eq!(fixture.host.state(), before);
    assert_eq!(
        fixture
            .host
            .history_next_stable_observation_time(fixture.binding)?,
        deadline
    );
    fixture.original_disk()
}

fn typed_fixture() -> TestResult<Fixture> {
    let mut fixture = Fixture::new()?;
    let typed = render::input(&mut fixture, FIRST, "a")?;
    assert!(typed.receipt().consumed_once());
    typed.consume()?;
    Ok(fixture)
}

fn capture_empty(fixture: &mut Fixture, time: f64) -> TestResult<render::Captured> {
    let mut input = render::raw_input(time, "");
    input.events.clear();
    input.focused = true;
    let binding = fixture.binding;
    let capture = render::run(fixture, input, time, binding)?;
    assert!(capture.receipt().consumed_once());
    assert!(
        capture
            .kuc_opaque_frame()
            .ui_selection_after_input()
            .snapshot()
            .is_some()
    );
    Ok(capture)
}
