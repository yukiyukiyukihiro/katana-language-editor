use super::{settings, snapshot};
use katana_language_editor::editing::{ByteSelection, EditingError};

const INPUT: &str = "# heading\nbody\n";
const REVISION: u64 = 7;

#[test]
fn changed_revision_rejects_prepared_candidate() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let selection = ByteSelection::new(0, 0);
    let before = snapshot(INPUT, selection, REVISION, false)?;
    let prepared = settings(dir.path()).prepare(&before)?;
    let current = snapshot(INPUT, selection, REVISION + 1, false)?;
    assert_eq!(
        prepared.candidate_for(&current),
        Err(EditingError::StaleRevision {
            expected: REVISION,
            actual: REVISION + 1,
        })
    );
    assert_eq!(current.text(), INPUT);
    assert_eq!(current.revision(), REVISION + 1);
    Ok(())
}

#[test]
fn same_revision_changed_text_or_selection_rejects_candidate()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let before = snapshot(INPUT, ByteSelection::new(0, 0), REVISION, false)?;
    let prepared = settings(dir.path()).prepare(&before)?;
    let different_text = snapshot("foreign\n", before.selection(), REVISION, false)?;
    let different_selection = snapshot(INPUT, ByteSelection::new(1, 0), REVISION, false)?;
    for current in [different_text, different_selection] {
        let unchanged = current.clone();
        assert_eq!(
            prepared.candidate_for(&current),
            Err(EditingError::PreimageMismatch)
        );
        assert_eq!(current, unchanged);
    }
    Ok(())
}

#[test]
fn newly_readonly_document_rejects_prepared_candidate() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let before = snapshot(INPUT, ByteSelection::new(0, 0), REVISION, false)?;
    let prepared = settings(dir.path()).prepare(&before)?;
    let current = snapshot(INPUT, before.selection(), REVISION, true)?;
    assert_eq!(
        prepared.candidate_for(&current),
        Err(EditingError::ReadOnly)
    );
    assert!(current.is_read_only());
    assert_eq!(current.text(), INPUT);
    Ok(())
}

#[test]
fn noop_also_rejects_stale_candidate_without_advancing_revision()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let before = snapshot("plain\n", ByteSelection::new(0, 0), REVISION, false)?;
    let prepared = settings(dir.path()).prepare(&before)?;
    let current = snapshot(before.text(), before.selection(), REVISION + 1, false)?;
    assert!(matches!(
        prepared.candidate_for(&current),
        Err(EditingError::StaleRevision { .. })
    ));
    assert_eq!(
        prepared
            .candidate_for(&before)?
            .ok_or("missing noop candidate")?,
        before
    );
    Ok(())
}
