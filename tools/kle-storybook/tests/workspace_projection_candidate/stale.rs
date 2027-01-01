use super::{
    TestResult,
    fixture::{A_SLOT, B_SLOT, Fixture},
    root::{RootSession, shift_left},
};
use egui::Event;
use kle_storybook_host::{DocumentState, HostError, WorkspaceEffectOutcome, WorkspaceRejection};

#[derive(Clone)]
pub(super) struct Capture {
    states: Vec<DocumentState>,
    errors: Vec<Option<String>>,
    disk: Vec<(std::path::PathBuf, Vec<u8>)>,
}

impl Capture {
    pub fn new(fixture: &Fixture) -> TestResult<Self> {
        Ok(Self {
            states: fixture.hosts.iter().map(|host| host.state()).collect(),
            errors: fixture
                .hosts
                .iter()
                .map(|host| host.last_effect_error())
                .collect(),
            disk: fixture.disk()?,
        })
    }
    pub fn unchanged(&self, fixture: &Fixture) -> TestResult {
        self.assert_snapshot(fixture, &self.errors)
    }

    pub fn current_a_rejected(&self, fixture: &Fixture, error: &HostError) -> TestResult {
        let mut expected = self.errors.clone();
        let notice = Some(error.to_string());
        assert_ne!(expected[A_SLOT], notice);
        expected[A_SLOT] = notice;
        self.assert_snapshot(fixture, &expected)
    }

    fn assert_snapshot(&self, fixture: &Fixture, errors: &[Option<String>]) -> TestResult {
        assert_eq!(
            fixture
                .hosts
                .iter()
                .map(|host| host.state())
                .collect::<Vec<_>>(),
            self.states
        );
        assert_eq!(
            fixture
                .hosts
                .iter()
                .map(|host| host.last_effect_error())
                .collect::<Vec<_>>(),
            errors
        );
        assert_eq!(fixture.disk()?, self.disk);
        Ok(())
    }
}

pub(super) fn deferred(fixture: &mut Fixture) -> TestResult<RootSession> {
    let mut root = fixture.session()?;
    root.focus()?;
    fixture.provider.effect_log()?.drain();
    root.queue(shift_left())?;
    assert_eq!(root.delivery.effects.len(), 1);
    Ok(root)
}

pub(super) fn reject(
    fixture: &Fixture,
    root: &mut RootSession,
    reason: WorkspaceRejection,
) -> TestResult {
    let capture = Capture::new(fixture)?;
    let log = fixture.provider.effect_log()?;
    assert_eq!(root.delivery.consume()?, 1);
    assert!(
        matches!(log.take(), Some(WorkspaceEffectOutcome::Rejected(actual)) if actual == reason)
    );
    capture.unchanged(fixture)
}

#[test]
fn v2_n2_switch_after_real_frame_before_apply_keeps_both_hosts_and_fs() -> TestResult {
    let mut fixture = Fixture::new(false)?;
    let mut root = deferred(&mut fixture)?;
    fixture.select(B_SLOT)?;
    reject(&fixture, &mut root, WorkspaceRejection::BindingChanged)
}

#[test]
fn v2_e1_aba_after_real_frame_invalidates_original_a() -> TestResult {
    let mut fixture = Fixture::new(false)?;
    let mut root = deferred(&mut fixture)?;
    fixture.select(B_SLOT)?;
    fixture.select(A_SLOT)?;
    reject(&fixture, &mut root, WorkspaceRejection::BindingChanged)
}

#[test]
fn v2_n2_old_global_r_rejects_even_when_host_was_not_changed() -> TestResult {
    use katana_language_editor::HostProjectionProvider;
    let mut fixture = Fixture::new(false)?;
    let mut root = deferred(&mut fixture)?;
    let _new = fixture
        .provider
        .synchronize_lease()
        .map_err(|error| format!("{error:?}"))?;
    reject(&fixture, &mut root, WorkspaceRejection::OldProjection)
}

#[test]
fn v2_n2_old_per_host_r_rejects_standalone_newer_projection() -> TestResult {
    use katana_language_editor::HostProjectionProvider;
    let mut fixture = Fixture::new(false)?;
    let mut root = deferred(&mut fixture)?;
    let mut standalone = kle_storybook_host::LeaseProvider::new(fixture.hosts[A_SLOT].clone());
    let _new = standalone
        .retain_lease()
        .map_err(|error| format!("{error:?}"))?;
    reject(&fixture, &mut root, WorkspaceRejection::OldProjection)
}

#[test]
fn v2_n2_real_edit_invalidates_old_expected_edit_revision_without_new_lease() -> TestResult {
    let mut fixture = Fixture::new(false)?;
    let mut root = fixture.session()?;
    root.focus()?;
    let before = fixture.hosts[A_SLOT].state();
    fixture.provider.effect_log()?.drain();
    assert_eq!(root.send(vec![Event::Text("x".into())])?, 1);
    assert!(fixture.hosts[A_SLOT].state().revision > before.revision);
    assert_eq!(fixture.hosts[A_SLOT].state().undo_len, before.undo_len + 1);
    fixture.provider.effect_log()?.drain();
    root.queue(shift_left())?;
    reject(&fixture, &mut root, WorkspaceRejection::OldEditRevision)
}

#[test]
fn d2_owner_borrow_fault_is_typed_without_old_error_slot_change() -> TestResult {
    let mut fixture = Fixture::new(false)?;
    let mut root = deferred(&mut fixture)?;
    let capture = Capture::new(&fixture)?;
    let log = fixture.provider.effect_log()?;
    let owner_ref = fixture.owner.borrow_mut();
    let effect = root.delivery.effects.pop().ok_or("effect")?;
    assert!(effect.consume_once().is_err());
    assert!(matches!(
        log.take(),
        Some(WorkspaceEffectOutcome::Fault(
            kle_storybook_host::WorkspaceProjectionError::OwnerBorrow
        ))
    ));
    drop(owner_ref);
    capture.unchanged(&fixture)
}
