use super::replacement::{ReplacementCase, TestResult, disk, selection_effect};
use crate::{DocumentState, WorkspaceEffectOutcome, WorkspaceRejection};
use katana_language_editor::editing::ByteSelection;

const EXPECTED_ANCHOR: usize = 3;
const EXPECTED_FOCUS: usize = 2;

struct Snapshot {
    old: DocumentState,
    current: DocumentState,
    old_notice: Option<String>,
    current_notice: Option<String>,
    disk: Vec<(std::path::PathBuf, Vec<u8>)>,
}

impl Snapshot {
    fn capture(case: &ReplacementCase) -> TestResult<Self> {
        Ok(Self {
            old: case.old.state(),
            current: case.current.state(),
            old_notice: case.old.last_effect_error(),
            current_notice: case.current.last_effect_error(),
            disk: disk(case.directory.path())?,
        })
    }

    fn unchanged(&self, case: &ReplacementCase) -> TestResult {
        assert_eq!(case.old.state(), self.old);
        assert_eq!(case.current.state(), self.current);
        self.notices_and_disk(case)
    }

    fn notices_and_disk(&self, case: &ReplacementCase) -> TestResult {
        assert_eq!(self.old_notice.as_deref(), Some("old-notice"));
        assert_eq!(self.current_notice.as_deref(), Some("new-notice"));
        assert_eq!(case.old.last_effect_error(), self.old_notice);
        assert_eq!(case.current.last_effect_error(), self.current_notice);
        assert_eq!(disk(case.directory.path())?, self.disk);
        Ok(())
    }
}

fn reject_old(case: &mut ReplacementCase) -> TestResult {
    assert!(case.log.take().is_none());
    let effect = case.stale.take().ok_or("missing stale opaque effect")?;
    effect
        .consume_once()
        .map_err(|error| format!("{error:?}"))?;
    assert!(matches!(
        case.log.take(),
        Some(WorkspaceEffectOutcome::Rejected(
            WorkspaceRejection::BindingChanged
        ))
    ));
    assert!(case.log.take().is_none());
    Ok(())
}

#[test]
fn d2_f3_replacement_rejects_opaque_effect_preserving_nonempty_notices() -> TestResult {
    let mut case = ReplacementCase::new()?;
    let before = Snapshot::capture(&case)?;
    reject_old(&mut case)?;
    before.unchanged(&case)
}

#[test]
fn d2_f3_current_scope_applies_after_stale_rejection_preserving_notices() -> TestResult {
    let mut case = ReplacementCase::new()?;
    let rejected_before = Snapshot::capture(&case)?;
    reject_old(&mut case)?;
    rejected_before.unchanged(&case)?;
    let effect = selection_effect(&case.owner)?;
    let before = Snapshot::capture(&case)?;
    effect
        .consume_once()
        .map_err(|error| format!("{error:?}"))?;
    assert!(matches!(
        case.log.take(),
        Some(WorkspaceEffectOutcome::Applied)
    ));
    assert!(case.log.take().is_none());
    let mut expected = before.current.clone();
    expected.selection = ByteSelection::new(EXPECTED_ANCHOR, EXPECTED_FOCUS);
    assert_ne!(expected.selection, before.current.selection);
    assert_eq!(case.current.state(), expected);
    assert_eq!(case.old.state(), before.old);
    before.notices_and_disk(&case)
}
