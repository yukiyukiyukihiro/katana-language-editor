use super::{Session, StageError, TIME, TestResult, debug_error, draw, fixture, input, support};

#[test]
fn ordered_origin_cannot_cross_frames_even_at_the_same_time() -> TestResult {
    let (host, mut session, context) = fixture()?;
    let state = host.state();
    let key = session.begin_session().map_err(debug_error)?;
    let origin = key.origin();
    let (_scope, projection) = host.begin_ordered_input(key)?;
    session.synchronize_stage(projection).map_err(debug_error)?;
    assert!(origin.first_pass().is_none());
    let expected = context.cumulative_frame_nr();
    let pending = draw(&mut session, &context, Vec::new())?;
    let (frame, time, before) = origin.first_pass().ok_or("missing origin")?;
    assert_eq!(frame, expected);
    assert_eq!(time.to_bits(), TIME.to_bits());
    assert!(before.snapshot().is_some());
    assert_eq!(
        before.snapshot(),
        pending.before_input_observation().snapshot()
    );
    reject_next_frame(&context, &mut session);
    assert_eq!(state, host.state());
    Ok(())
}

#[test]
fn ordered_origin_cannot_cross_contexts_at_the_same_frame_and_time() -> TestResult {
    let (host, mut session, _) = fixture()?;
    let key = session.begin_session().map_err(debug_error)?;
    let origin = key.origin();
    let (_scope, projection) = host.begin_ordered_input(key)?;
    session.synchronize_stage(projection).map_err(debug_error)?;
    let context = egui::Context::default();
    let other = egui::Context::default();
    let _pending = draw(&mut session, &context, Vec::new())?;
    let (frame, time, _) = origin.first_pass().ok_or("missing origin")?;
    assert_eq!(other.cumulative_frame_nr(), frame);
    assert_eq!(time.to_bits(), TIME.to_bits());
    reject_next_frame(&other, &mut session);
    Ok(())
}

fn reject_next_frame(context: &egui::Context, session: &mut Session) {
    let mut raw = input(TIME, Vec::new());
    support::set_viewport(&mut raw);
    let output = context.run_ui(raw, |ui| {
        assert!(matches!(
            session.show_current_unforwarded(ui),
            Err(StageError::Mismatch)
        ));
    });
    output.drop_without_applying_deltas();
}
