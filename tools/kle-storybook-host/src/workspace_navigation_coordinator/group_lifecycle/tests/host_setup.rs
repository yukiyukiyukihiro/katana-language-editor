use super::support::{Fixture, TestResult};
use crate::FunctionalEditorHost;
use katana_language_editor::editing::{ByteSelection, EditTransaction};

pub(super) fn edit(
    host: &FunctionalEditorHost,
    text: &str,
    selection: ByteSelection,
) -> TestResult {
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    let transaction = EditTransaction::new(state.snapshot(), text, selection)?;
    state.apply_transaction(transaction)?;
    Ok(())
}

pub(super) fn prepare(f: &mut Fixture) -> TestResult {
    let paths = f.nav.paths().map(ToOwned::to_owned).collect::<Vec<_>>();
    for path in paths {
        f.nav.registry.activate_text(&path, false)?;
        let host = f.nav.active_host().ok_or("prepare host")?;
        prepare_host(host)?;
        *host.effect_error_slot().borrow_mut() = Some(path.display().to_string());
    }
    Ok(())
}

pub(super) fn prepare_a(f: &mut Fixture) -> TestResult {
    f.select("A")?;
    prepare_host(f.nav.active_host().ok_or("A host")?)
}

fn prepare_host(host: &FunctionalEditorHost) -> TestResult {
    if !host.state().read_only {
        if !host.state().dirty {
            edit(host, "first", ByteSelection::new(5, 2))?;
            edit(host, "second", ByteSelection::new(4, 1))?;
            host.shared().borrow_mut().undo()?;
        }
        assert_eq!((host.state().undo_len, host.state().redo_len), (1, 1));
        assert_eq!(host.state().text, "first");
        assert_eq!(host.state().selection, ByteSelection::new(5, 2));
        host.shared().borrow_mut().prepare_save()?;
    }
    host.allocate_projection_revision()?;
    Ok(())
}

pub(super) fn roundtrip(host: &FunctionalEditorHost) -> TestResult {
    if host.state().read_only {
        return readonly(host);
    }
    if host.state().undo_len == 0 {
        return clean(host);
    }
    let before = host.state();
    assert_eq!(before.text, "first");
    assert_eq!(before.selection, ByteSelection::new(5, 2));
    assert!(before.dirty);
    host.shared().borrow_mut().redo()?;
    assert_eq!(host.state().text, "second");
    assert_eq!(host.state().selection, ByteSelection::new(4, 1));
    assert_eq!((host.state().undo_len, host.state().redo_len), (2, 0));
    host.shared().borrow_mut().undo()?;
    assert_eq!(host.state().text, "first");
    assert_eq!(host.state().selection, before.selection);
    assert_eq!(host.state().revision, before.revision + 2);
    assert_eq!((host.state().undo_len, host.state().redo_len), (1, 1));
    Ok(())
}

fn readonly(host: &FunctionalEditorHost) -> TestResult {
    let before = host.state();
    assert!(edit(host, "forbidden", ByteSelection::new(0, 0)).is_err());
    assert_eq!(host.state(), before);
    Ok(())
}

fn clean(host: &FunctionalEditorHost) -> TestResult {
    let before = host.state();
    assert!(!before.dirty);
    assert_eq!((before.undo_len, before.redo_len), (0, 0));
    host.shared().borrow_mut().undo()?;
    assert_eq!(host.state(), before);
    Ok(())
}
