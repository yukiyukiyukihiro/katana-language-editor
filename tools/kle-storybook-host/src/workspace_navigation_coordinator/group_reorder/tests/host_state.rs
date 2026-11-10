use super::{TestResult, fixture::Fixture};
use crate::{DocumentState, FunctionalEditorHost};
use katana_language_editor::editing::{ByteSelection, EditTransaction};
use std::{cell::RefCell, rc::Rc};

pub struct HostState {
    host: FunctionalEditorHost,
    state: Rc<RefCell<crate::host::State>>,
    effect: Rc<RefCell<Option<String>>>,
    document: DocumentState,
    effect_value: Option<String>,
    saved: u64,
    pending: Option<u64>,
    projection: u64,
    storage: String,
    storage_pending: bool,
}

impl HostState {
    pub fn take(host: &FunctionalEditorHost) -> Self {
        let state = host.shared();
        let borrowed = state.borrow();
        Self {
            host: host.clone(),
            state: Rc::clone(&state),
            effect: host.effect_error_slot(),
            document: host.state(),
            effect_value: host.last_effect_error(),
            saved: borrowed.saved_revision,
            pending: borrowed.pending_save_revision,
            projection: borrowed.latest_projection_revision,
            storage: borrowed.storage.text().to_owned(),
            storage_pending: borrowed.storage.has_pending_save(),
        }
    }

    pub fn assert_unchanged(&self) {
        assert!(Rc::ptr_eq(&self.state, &self.host.shared()));
        assert!(Rc::ptr_eq(&self.effect, &self.host.effect_error_slot()));
        assert_eq!(self.host.state(), self.document);
        assert_eq!(self.host.last_effect_error(), self.effect_value);
        let state = self.state.borrow();
        assert_eq!(state.saved_revision, self.saved);
        assert_eq!(state.pending_save_revision, self.pending);
        assert_eq!(state.latest_projection_revision, self.projection);
        assert_eq!(state.storage.text(), self.storage);
        assert_eq!(state.storage.has_pending_save(), self.storage_pending);
    }
}

pub(super) fn seed(f: &mut Fixture) -> TestResult {
    for (path, host) in &f.hosts {
        if !host.state().read_only {
            edit(host, "first", ByteSelection::new(5, 2))?;
            edit(host, "second", ByteSelection::new(4, 1))?;
            host.shared().borrow_mut().undo()?;
            host.shared().borrow_mut().prepare_save()?;
            assert!(host.state().dirty);
            assert_eq!((host.state().undo_len, host.state().redo_len), (1, 1));
        }
        host.allocate_projection_revision()?;
        *host.effect_error_slot().borrow_mut() = Some(path.display().to_string());
    }
    Ok(())
}

fn edit(host: &FunctionalEditorHost, text: &str, selection: ByteSelection) -> TestResult {
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    let transaction = EditTransaction::new(state.snapshot(), text, selection)?;
    state.apply_transaction(transaction)?;
    Ok(())
}

pub(super) fn assert_live(f: &mut Fixture) -> TestResult {
    let active = f
        .nav
        .active_path()
        .ok_or("active expected for live identity check")?
        .to_owned();
    for (path, original) in &f.hosts {
        f.nav.registry.activate_text(path, false)?;
        let live = f.nav.active_host().ok_or("live record absent")?;
        assert!(Rc::ptr_eq(&live.shared(), &original.shared()));
        assert!(Rc::ptr_eq(
            &live.effect_error_slot(),
            &original.effect_error_slot()
        ));
    }
    f.nav.registry.activate_text(&active, false)?;
    Ok(())
}

pub(super) fn assert_history(f: &Fixture) -> TestResult {
    for (_, host) in &f.hosts {
        if host.state().read_only {
            let before = host.state();
            assert!(edit(host, "forbidden", ByteSelection::new(0, 0)).is_err());
            assert_eq!(host.state(), before);
        } else {
            assert_eq!(host.state().text, "first");
            assert_eq!(host.state().selection, ByteSelection::new(5, 2));
            host.shared().borrow_mut().redo()?;
            assert_eq!(host.state().text, "second");
            assert_eq!(host.state().selection, ByteSelection::new(4, 1));
            host.shared().borrow_mut().undo()?;
            assert_eq!(host.state().text, "first");
            assert_eq!((host.state().undo_len, host.state().redo_len), (1, 1));
        }
    }
    Ok(())
}
