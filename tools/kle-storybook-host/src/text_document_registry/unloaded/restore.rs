use super::legacy::assert_storage_error;
use super::{Activation, ByteSelection, Capture, Fixture, FunctionalEditorHost, Path, PathBuf};
use super::{RecordContent, TestResult, edit, explicit_text, fs, with_fs};

const OTHER_DIRTY_SELECTION_ANCHOR: usize = 3;
const REAPPENDED_DOCUMENT_SLOT: usize = 5;
const OTHER_ACTIVE_SLOT: usize = 4;
const INVALID_FF: u8 = 0xff;
const INVALID_FE: u8 = 0xfe;

#[test]
fn legacy_restore_into_background_slot_preserves_saved_pin_and_sort_on_success_or_failure()
-> TestResult {
    with_fs(|root| {
        for saved_pin in [false, true] {
            for succeeds in [false, true] {
                restore_case(root, saved_pin, succeeds)?;
            }
        }
        Ok(())
    })
}

fn prepared(root: &Path, saved_pin: bool) -> TestResult<(Fixture, FunctionalEditorHost)> {
    let mut fixture = Fixture::new(root, Some(0))?;
    let extra = root.join("other.md");
    fs::write(&extra, "other disk")?;
    fixture.registry.activate_text(&extra, false)?;
    let other = fixture
        .registry
        .active_host()
        .ok_or("other host missing")?
        .clone();
    edit(
        &other,
        "other dirty",
        ByteSelection::new(OTHER_DIRTY_SELECTION_ANCHOR, 1),
    )?;
    fixture.registry.records[0].is_pinned = saved_pin;
    assert_eq!(
        fixture.registry.force_close(0),
        Some(fixture.paths[0].clone())
    );
    assert_eq!(
        fixture.registry.append_unloaded(&fixture.paths[0]),
        REAPPENDED_DOCUMENT_SLOT
    );
    fixture.registry.records[0].is_pinned = true;
    fixture.registry.records[REAPPENDED_DOCUMENT_SLOT].is_pinned = !saved_pin;
    fixture.registry.active = Some(OTHER_ACTIVE_SLOT);
    Ok((fixture, other))
}

fn restore_case(root: &Path, saved_pin: bool, succeeds: bool) -> TestResult {
    let (mut fixture, other) = prepared(root, saved_pin)?;
    let before = Capture::new(&fixture.registry);
    let other_state = other.state();
    let old = fixture.writable.clone();
    let recent = fixture
        .registry
        .recently_closed
        .iter()
        .take(2)
        .cloned()
        .collect::<Vec<_>>();
    let actual_pin = if succeeds { saved_pin } else { !saved_pin };
    if succeeds {
        success_restore(&mut fixture, &old)?;
    } else {
        fail_restore(&mut fixture)?;
    }
    assert_order(&fixture, actual_pin, succeeds, root)?;
    assert_eq!(other.state(), other_state);
    before.restored(&fixture.registry, saved_pin, succeeds)?;
    before.external()?;
    before.recent(&fixture.registry, &recent);
    fixture.assert_external()
}

fn fail_restore(fixture: &mut Fixture) -> TestResult {
    fs::write(&fixture.paths[0], [INVALID_FF, INVALID_FE])?;
    let expected = FunctionalEditorHost::with_file(&fixture.paths[0], true)
        .err()
        .ok_or("invalid bytes loaded")?;
    let error = fixture
        .registry
        .restore_last_text(true)
        .err()
        .ok_or("restore succeeded")?;
    assert_eq!(
        error.attempted_path.as_os_str(),
        fixture.paths[0].as_os_str()
    );
    assert_storage_error(&error.source, &expected)?;
    let slot = fixture
        .registry
        .records
        .iter()
        .find(|r| r.raw_path == fixture.paths[0])
        .ok_or("failed placeholder disappeared")?;
    assert!(matches!(slot.content, RecordContent::Unloaded));
    assert_eq!(fs::read(&fixture.paths[0])?, [INVALID_FF, INVALID_FE]);
    Ok(())
}

fn assert_order(fixture: &Fixture, pinned: bool, success: bool, root: &Path) -> TestResult {
    let expected = expected_order(fixture, root, pinned);
    let registry = &fixture.registry;
    assert_eq!(
        registry.paths().map(PathBuf::from).collect::<Vec<_>>(),
        expected
    );
    assert_eq!(registry.open_count(), 6);
    let record = registry
        .records
        .iter()
        .find(|r| r.raw_path == fixture.paths[0])
        .ok_or("a missing")?;
    assert_eq!(record.is_pinned, pinned);
    let active = if success {
        fixture.paths[0].clone()
    } else {
        root.join("other.md")
    };
    assert_eq!(registry.active_path(), Some(active.as_path()));
    assert!(
        explicit_text(&registry.records[if pinned { 5 } else { 4 }])?
            .state()
            .dirty
    );
    assert_restore_disk(fixture, root)
}

fn expected_order(fixture: &Fixture, root: &Path, pinned: bool) -> Vec<PathBuf> {
    let [a, b, c, d, e] = fixture.paths.clone();
    let f = root.join("other.md");
    if pinned {
        vec![b, a, c, d, e, f]
    } else {
        vec![b, c, d, e, f, a]
    }
}

fn assert_restore_disk(fixture: &Fixture, root: &Path) -> TestResult {
    assert_eq!(fs::read(&fixture.paths[1])?, b"disk");
    assert!(!fixture.paths[2].exists());
    assert_eq!(fs::read(&fixture.paths[3])?, [INVALID_FF, INVALID_FE]);
    assert_eq!(fs::read(&fixture.paths[4])?, b"disk");
    assert_eq!(fs::read(root.join("other.md"))?, b"other disk");
    Ok(())
}

fn success_restore(fixture: &mut Fixture, old: &FunctionalEditorHost) -> TestResult {
    assert_eq!(
        fixture.registry.restore_last_text(true)?,
        Some(Activation::Reused)
    );
    let host = fixture
        .registry
        .active_host()
        .ok_or("restored host missing")?;
    assert_eq!(host.state().text, "disk");
    assert!(host.state().read_only);
    assert!(!std::rc::Rc::ptr_eq(&old.shared(), &host.shared()));
    assert!(!std::rc::Rc::ptr_eq(
        &old.effect_error_slot(),
        &host.effect_error_slot()
    ));
    assert_eq!(fs::read(&fixture.paths[0])?, b"disk");
    Ok(())
}
