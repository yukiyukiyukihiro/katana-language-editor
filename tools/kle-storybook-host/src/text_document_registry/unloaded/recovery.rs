use super::captured_host::Loaded;
use super::{Activation, ByteSelection, Fixture, RecordContent, TestResult};
use super::{edit, explicit_text, fs, history, with_fs};

const FIRST_EDIT_ANCHOR: usize = 5;
const SECOND_EDIT_ANCHOR: usize = 4;

#[test]
fn unloaded_legacy_retry_reads_once_then_keeps_external_rc_history_and_readonly() -> TestResult {
    for read_only in [false, true] {
        for slot in [2, 3] {
            with_fs(|root| recover(root, slot, read_only))?;
        }
    }
    Ok(())
}

fn recover(root: &std::path::Path, slot: usize, read_only: bool) -> TestResult {
    let mut fixture = Fixture::new(root, Some(0))?;
    fixture.registry.records[slot].is_pinned = true;
    let path = fixture.paths[slot].clone();
    assert!(fixture.registry.activate_text(&path, read_only).is_err());
    assert_eq!(fixture.registry.active, Some(0));
    assert!(matches!(
        fixture.registry.records[slot].content,
        RecordContent::Unloaded
    ));
    fs::write(&path, "repaired")?;
    assert_eq!(
        fixture.registry.activate_text(&path, read_only)?,
        Activation::Reused
    );
    let host = explicit_text(&fixture.registry.records[slot])?.clone();
    assert_eq!(host.state().text, "repaired");
    assert_eq!(host.state().read_only, read_only);
    exercise(&host, read_only)?;
    reselect(&mut fixture, slot, read_only, &host)
}

fn exercise(host: &super::FunctionalEditorHost, read_only: bool) -> TestResult {
    if read_only {
        let before = host.state();
        let error = edit(host, "blocked", ByteSelection::new(0, 0))
            .err()
            .ok_or("readonly edit succeeded")?;
        assert!(matches!(
            error,
            super::HostError::Editing(katana_language_editor::editing::EditingError::ReadOnly)
        ));
        assert_eq!(host.state(), before);
    } else {
        edit(host, "first", ByteSelection::new(FIRST_EDIT_ANCHOR, 2))?;
        edit(host, "second", ByteSelection::new(SECOND_EDIT_ANCHOR, 1))?;
        history(host, false)?;
        super::roundtrip(host)?;
    }
    Ok(())
}

#[test]
fn loaded_legacy_reverse_policy_reuses_full_host_without_reading_disk() -> TestResult {
    with_fs(|root| {
        let mut fixture = Fixture::new(root, Some(1))?;
        let writable = Loaded::new(&fixture.writable);
        let readonly = Loaded::new(&fixture.readonly);
        fs::remove_file(&fixture.paths[0])?;
        fs::write(&fixture.paths[4], [0xff])?;
        assert_eq!(
            fixture.registry.activate_text(&fixture.paths[0], true)?,
            Activation::Reused
        );
        writable.unchanged(super::super::active(&fixture.registry)?)?;
        assert_eq!(
            fixture.registry.activate_text(&fixture.paths[4], false)?,
            Activation::Reused
        );
        readonly.unchanged(super::super::active(&fixture.registry)?)?;
        assert_eq!(fixture.registry.open_count(), 5);
        assert!(!fixture.paths[0].exists());
        assert_eq!(fs::read(&fixture.paths[4])?, [0xff]);
        fixture.assert_external()
    })
}

fn reselect(
    fixture: &mut Fixture,
    slot: usize,
    read_only: bool,
    host: &super::FunctionalEditorHost,
) -> TestResult {
    let path = fixture.paths[slot].clone();
    let loaded = Loaded::new(host);
    let count = fixture.registry.open_count();
    let recent = fixture.registry.recently_closed.clone();
    fs::write(&path, "external")?;
    assert_eq!(
        fixture.registry.activate_text(&path, !read_only)?,
        Activation::Reused
    );
    loaded.unchanged(explicit_text(&fixture.registry.records[slot])?)?;
    assert_eq!(fixture.registry.open_count(), count);
    assert_eq!(fixture.registry.recently_closed, recent);
    assert!(fixture.registry.records[slot].is_pinned);
    assert_eq!(fixture.registry.active, Some(slot));
    assert_eq!(fs::read(&path)?, b"external");
    Ok(())
}
