use super::{Event, ImeEvent, InputTranscript, ObservedBatch, RawInput};

fn batch(events: Vec<Event>, focused: bool) -> std::io::Result<ObservedBatch> {
    ObservedBatch::from_raw(&RawInput {
        events,
        focused,
        ..RawInput::default()
    })
    .ok_or_else(|| super::invalid("root viewport and nonempty events required by this fixture"))
}

fn preedit() -> Event {
    Event::Ime(ImeEvent::Preedit {
        text: "\u{306b}\u{307b}\u{3093}\u{3054}".to_owned(),
        active_range_chars: None,
    })
}

fn commit(text: &str) -> Event {
    Event::Ime(ImeEvent::Commit(text.to_owned()))
}

#[test]
fn exact_ime_commits_complete_on_the_last_batch() -> std::io::Result<()> {
    let mut input = InputTranscript::default();
    assert!(!input.record(10, batch(vec![preedit()], true)?)?);
    assert!(!input.record(11, batch(vec![commit("\u{65e5}\u{672c}\u{8a9e}")], true)?)?);
    assert!(input.record(12, batch(vec![commit("\u{2b50}\u{fe0f}")], true)?)?);
    assert_eq!(input.committed, super::EXPECTED_COMMIT);
    assert_eq!(input.batches[2].frame, 12);
    Ok(())
}

#[test]
fn missing_preedit_unfocused_replay_and_paste_cannot_certify_input() -> std::io::Result<()> {
    for rejected in [
        batch(vec![commit(super::EXPECTED_COMMIT)], true)?,
        batch(vec![preedit(), commit(super::EXPECTED_COMMIT)], false)?,
        batch(
            vec![preedit(), Event::Paste(super::EXPECTED_COMMIT.to_owned())],
            true,
        )?,
    ] {
        assert!(InputTranscript::default().record(10, rejected).is_err());
    }
    let mut input = InputTranscript::default();
    assert!(!input.record(10, batch(vec![preedit()], true)?)?);
    assert!(
        input
            .record(10, batch(vec![commit(super::EXPECTED_COMMIT)], true)?)
            .is_err()
    );
    Ok(())
}

#[test]
fn emoji_without_vs16_does_not_complete_and_hollow_star_is_rejected() -> std::io::Result<()> {
    let mut input = InputTranscript::default();
    assert!(!input.record(
        10,
        batch(
            vec![preedit(), commit("\u{65e5}\u{672c}\u{8a9e}\u{2b50}")],
            true
        )?
    )?);
    assert!(
        input
            .record(11, batch(vec![commit("\u{2606}")], true)?)
            .is_err()
    );
    Ok(())
}
