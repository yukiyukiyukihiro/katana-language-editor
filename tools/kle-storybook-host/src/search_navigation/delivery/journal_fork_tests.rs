use super::*;
use katana_ui_core::text_surface::{TextSurfaceEvent, TextSurfaceScrollRequestRejection};

type TestResult = Result<(), Box<dyn std::error::Error>>;
const EDIT_REVISION: u64 = 7;
const PROJECTION_REVISION: u64 = 10;

fn add(state: &mut SearchNavigationState, row: usize) -> TestResult {
    state.activate_gutter(row, EDIT_REVISION, PROJECTION_REVISION)?;
    let token = state.pending().ok_or("missing request")?.token;
    let event = TextSurfaceEvent::ScrollRequestRejected {
        token,
        reason: TextSurfaceScrollRequestRejection::LogicalRowNotFound,
    };
    state.delivery_view().capture(&[event]).reject();
    Ok(())
}

fn same(left: &[Rc<Receipt>], right: &[Rc<Receipt>]) -> bool {
    left.len() == right.len() && left.iter().zip(right).all(|(a, b)| Rc::ptr_eq(a, b))
}

#[test]
fn dropping_fork_or_prepared_never_changes_original() -> TestResult {
    let mut original = SearchNavigationState::default();
    add(&mut original, 1)?;
    let before = original.journal.snapshot();
    let mut candidate = original.clone();
    let fork = candidate.fork_journal();
    candidate.journal.complete(before.clone());
    add(&mut candidate, 2)?;
    assert!(same(&original.journal.snapshot(), &before));
    drop(fork);
    assert!(same(&original.journal.snapshot(), &before));
    let mut candidate = original.clone();
    let fork = candidate.fork_journal();
    candidate.journal.complete(before.clone());
    let prepared = candidate
        .prepare_journal_commit(fork)
        .map_err(|_| "wrong journal")?;
    assert!(same(&original.journal.snapshot(), &before));
    drop(prepared);
    assert!(same(&original.journal.snapshot(), &before));
    Ok(())
}

#[test]
fn commit_merges_identity_delta_and_preserves_original_changes() -> TestResult {
    let mut original = SearchNavigationState::default();
    add(&mut original, 1)?;
    add(&mut original, 2)?;
    let base = original.journal.snapshot();
    let mut candidate = original.clone();
    let fork = candidate.fork_journal();
    candidate.journal.complete(vec![base[0].clone()]);
    add(&mut candidate, 3)?;
    let local = candidate.journal.snapshot();
    original.journal.complete(vec![base[1].clone()]);
    add(&mut original, 4)?;
    let late_original = original.journal.snapshot();
    let prepared = candidate
        .prepare_journal_commit(fork)
        .map_err(|_| "wrong journal")?;
    assert!(same(&original.journal.snapshot(), &late_original));
    prepared.commit();
    assert!(same(
        &original.journal.snapshot(),
        &[late_original[1].clone(), local[1].clone()]
    ));
    assert!(Rc::ptr_eq(
        &candidate.journal.pending,
        &original.journal.pending
    ));
    Ok(())
}

#[test]
fn commit_reads_local_after_prepare() -> TestResult {
    let mut original = SearchNavigationState::default();
    add(&mut original, 1)?;
    let base = original.journal.snapshot();
    let mut candidate = original.clone();
    let fork = candidate.fork_journal();
    let mut late_local = candidate.clone();
    let prepared = candidate
        .prepare_journal_commit(fork)
        .map_err(|_| "wrong journal")?;
    late_local.journal.complete(base);
    add(&mut late_local, 2)?;
    let local = late_local.journal.snapshot();
    assert_eq!(original.journal.snapshot().len(), 1);
    prepared.commit();
    assert!(same(&original.journal.snapshot(), &local));
    Ok(())
}

#[test]
fn wrong_candidate_is_unchanged_and_fork_can_still_be_prepared() -> TestResult {
    let mut original = SearchNavigationState::default();
    add(&mut original, 1)?;
    let mut candidate = original.clone();
    let fork = candidate.fork_journal();
    add(&mut candidate, 2)?;
    let original_before = original.journal.snapshot();
    let local_before = candidate.journal.snapshot();
    let mut wrong = SearchNavigationState::default();
    add(&mut wrong, 3)?;
    let wrong_before = wrong.journal.snapshot();
    let fork = match wrong.prepare_journal_commit(fork) {
        Ok(_) => return Err("wrong candidate accepted".into()),
        Err(fork) => fork,
    };
    assert!(same(&original.journal.snapshot(), &original_before));
    assert!(same(&candidate.journal.snapshot(), &local_before));
    assert!(same(&wrong.journal.snapshot(), &wrong_before));
    let prepared = candidate
        .prepare_journal_commit(fork)
        .map_err(|_| "wrong journal")?;
    prepared.commit();
    assert!(same(&original.journal.snapshot(), &local_before));
    Ok(())
}
