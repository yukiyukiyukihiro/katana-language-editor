use super::{
    TestResult,
    fixture::{A_SLOT, Fixture},
    stale::{Capture, deferred, reject},
};
use egui::Event;
use kle_storybook_host::{WorkspaceEffectOutcome, WorkspaceRejection};

fn close_active(fixture: &Fixture) -> TestResult {
    let index = fixture
        .owner
        .borrow()
        .view()
        .raw_active_index
        .ok_or("active index")?;
    fixture
        .owner
        .borrow_mut()
        .force_close_document(index)?
        .binding_epoch?;
    Ok(())
}

#[test]
fn v2_n2_same_path_replacement_rejects_old_rc_pair() -> TestResult {
    let mut fixture = Fixture::new(false)?;
    let mut root = deferred(&mut fixture)?;
    close_active(&fixture)?;
    fixture.select(A_SLOT)?;
    let current = fixture.owner.borrow().view().active.clone();
    reject(&fixture, &mut root, WorkspaceRejection::BindingChanged)?;
    assert_eq!(fixture.owner.borrow().view().active, current);
    Ok(())
}

#[test]
fn v2_n2_close_to_noactive_rejects_old_handler() -> TestResult {
    let mut fixture = Fixture::new(false)?;
    let mut root = deferred(&mut fixture)?;
    close_active(&fixture)?;
    close_active(&fixture)?;
    reject(&fixture, &mut root, WorkspaceRejection::NonText)
}

#[test]
fn v2_n2_owner_drop_is_observable_without_host_or_file_mutation() -> TestResult {
    let mut fixture = Fixture::new(false)?;
    let mut root = deferred(&mut fixture)?;
    let log = fixture.provider.effect_log()?;
    let before = fixture
        .hosts
        .iter()
        .map(|host| (host.state(), host.last_effect_error()))
        .collect::<Vec<_>>();
    let disk = fixture.disk()?;
    drop(fixture.provider);
    drop(fixture.owner);
    assert_eq!(root.delivery.consume()?, 1);
    assert!(matches!(
        log.take(),
        Some(WorkspaceEffectOutcome::Rejected(
            WorkspaceRejection::OwnerDropped
        ))
    ));
    for (host, expected) in fixture.hosts.iter().zip(before) {
        assert_eq!((host.state(), host.last_effect_error()), expected);
    }
    for (path, bytes) in disk {
        assert_eq!(std::fs::read(path)?, bytes);
    }
    Ok(())
}

#[test]
fn d2_readonly_input_keeps_real_file_revision_history_and_error() -> TestResult {
    let mut fixture = Fixture::new(true)?;
    let mut root = fixture.session()?;
    root.focus()?;
    let capture = Capture::new(&fixture)?;
    let log = fixture.provider.effect_log()?;
    log.drain();
    root.send(vec![Event::Text("blocked".into())])?;
    let _outcome = log.take();
    assert!(!root.delivery.text.iter().any(|event| matches!(
        event,
        katana_ui_core::text_surface::TextSurfaceEvent::TextArea(
            katana_ui_core::atom::TextAreaEvent::Change(_)
        )
    )));
    capture.unchanged(&fixture)
}

#[test]
fn d2_same_root_switch_to_empty_and_back_keeps_identity() -> TestResult {
    let mut fixture = Fixture::new(false)?;
    let mut root = fixture.session()?;
    let identity = root.queue(Vec::new())?.record().identity().to_owned();
    root.delivery.consume()?;
    close_active(&fixture)?;
    close_active(&fixture)?;
    root.synchronize(&mut fixture.provider)?;
    assert_eq!(
        root.queue(vec![Event::Text("blocked".into())])?
            .record()
            .identity(),
        identity
    );
    root.delivery.consume()?;
    fixture.select(A_SLOT)?;
    root.synchronize(&mut fixture.provider)?;
    assert_eq!(root.queue(Vec::new())?.record().identity(), identity);
    root.delivery.consume()?;
    Ok(())
}

#[test]
fn v2_n2_unloaded_rejects_old_effect_and_synchronizes_same_root() -> TestResult {
    use kle_storybook_host::{DocumentSelectionOutcome, SelectionIntent};
    let mut fixture = Fixture::new(false)?;
    let mut root = deferred(&mut fixture)?;
    let missing = fixture.directory.path().join("not-yet-created.md");
    let identity = root.identity()?.to_owned();
    let mut owner = fixture.owner.borrow_mut();
    owner
        .select_document(&missing, SelectionIntent::Background)?
        .binding_epoch?;
    let report = owner.select_document(&missing, SelectionIntent::Foreground)?;
    report.binding_epoch?;
    assert!(matches!(
        report.outcome.outcome,
        DocumentSelectionOutcome::RetainedUnloaded(_)
    ));
    drop(owner);
    reject(&fixture, &mut root, WorkspaceRejection::NonText)?;
    let before = Capture::new(&fixture)?;
    root.synchronize(&mut fixture.provider)?;
    let frame = root.queue(vec![Event::Text("blocked".into())])?;
    assert_eq!(frame.record().identity(), identity);
    root.delivery.consume()?;
    before.unchanged(&fixture)
}
