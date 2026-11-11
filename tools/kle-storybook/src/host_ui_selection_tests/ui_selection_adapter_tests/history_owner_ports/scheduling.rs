use super::*;

const MIN_STABLE_SECONDS: f64 = 1.0;

#[test]
fn direct_history_scheduling_returns_none_without_changing_the_owner() -> TestResult {
    let fixture = Fixture::new()?;
    let before = fixture.host.state();

    assert_eq!(
        fixture
            .host
            .history_next_stable_observation_time(fixture.binding)?,
        None
    );
    assert_eq!(fixture.host.state(), before);
    fixture.original_disk()
}

#[test]
fn observed_history_scheduling_uses_actual_input_and_is_repeatable() -> TestResult {
    let mut fixture = Fixture::new()?;
    fixture.input(FIRST, vec![egui::Event::Text("a".into())])?;
    fixture.input(RAPID, vec![egui::Event::Text("b".into())])?;
    let before = fixture.host.state();

    let next = fixture
        .host
        .history_next_stable_observation_time(fixture.binding)?
        .ok_or("observed history did not provide a stable observation time")?;
    assert!(next >= RAPID + MIN_STABLE_SECONDS);
    assert_eq!(
        fixture
            .host
            .history_next_stable_observation_time(fixture.binding)?,
        Some(next)
    );
    assert_eq!(fixture.host.state(), before);
    assert_eq!(before.text, "ab");
    fixture.original_disk()
}

#[test]
fn scheduling_rejects_foreign_document_and_root_without_mutation() -> TestResult {
    let mut fixture = Fixture::new()?;
    let before = fixture.host.state();
    let mut foreign_document = fixture.binding;
    foreign_document.document = "7f381df7-993a-4802-8a45-88976ae29669".parse()?;
    assert_binding_refused(&fixture.host, foreign_document)?;
    assert_eq!(fixture.host.state(), before);
    fixture.original_disk()?;

    fixture.input(FIRST, vec![egui::Event::Text("a".into())])?;
    fixture.input(RAPID, vec![egui::Event::Text("b".into())])?;
    let before = fixture.host.state();
    let mut foreign_root = fixture.binding;
    foreign_root.root = "9bbf6808-8390-4351-bf99-f7d947ae1bcb".parse()?;
    assert_binding_refused(&fixture.host, foreign_root)?;
    assert_eq!(fixture.host.state(), before);
    fixture.original_disk()
}

fn assert_binding_refused(
    host: &FunctionalEditorHost,
    binding: kle_storybook_host::HistoryBinding,
) -> TestResult {
    assert!(matches!(
        host.history_next_stable_observation_time(binding),
        Err(HostError::History(
            kle_storybook_host::HistoryTransitionError::BindingMismatch
        ))
    ));
    Ok(())
}
