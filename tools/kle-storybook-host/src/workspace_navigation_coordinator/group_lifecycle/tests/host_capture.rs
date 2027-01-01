use super::support::{Fixture, TestResult};
use crate::{DocumentState, FunctionalEditorHost};
use std::{cell::RefCell, path::PathBuf, rc::Rc};

pub struct HostCapture {
    pub path: PathBuf,
    pub host: FunctionalEditorHost,
    document: DocumentState,
    state: Rc<RefCell<crate::host::State>>,
    effect: Rc<RefCell<Option<String>>>,
    effect_value: Option<String>,
    saved: u64,
    pending: Option<u64>,
    projection: u64,
    storage_text: String,
    storage_pending: bool,
}

impl HostCapture {
    fn new(path: PathBuf, host: FunctionalEditorHost) -> Self {
        let state = host.shared();
        let s = state.borrow();
        let effect = host.effect_error_slot();
        let effect_value = effect.borrow().clone();
        Self {
            path,
            document: host.state(),
            host,
            effect,
            effect_value,
            state: Rc::clone(&state),
            saved: s.saved_revision,
            pending: s.pending_save_revision,
            projection: s.latest_projection_revision,
            storage_text: s.storage.text().to_owned(),
            storage_pending: s.storage.has_pending_save(),
        }
    }

    pub fn unchanged(&self) {
        assert_eq!(self.host.state(), self.document);
        assert!(Rc::ptr_eq(&self.state, &self.host.shared()));
        assert!(Rc::ptr_eq(&self.effect, &self.host.effect_error_slot()));
        assert_eq!(self.host.last_effect_error(), self.effect_value);
        let s = self.state.borrow();
        assert_eq!(s.saved_revision, self.saved);
        assert_eq!(s.pending_save_revision, self.pending);
        assert_eq!(s.latest_projection_revision, self.projection);
        assert_eq!(s.storage.text(), self.storage_text);
        assert_eq!(s.storage.has_pending_save(), self.storage_pending);
    }

    pub fn live(&self, f: &mut Fixture) -> TestResult {
        f.nav.registry.activate_text(&self.path, false)?;
        let live = f.nav.active_host().ok_or("live host missing")?;
        assert!(Rc::ptr_eq(&self.state, &live.shared()));
        assert!(Rc::ptr_eq(&self.effect, &live.effect_error_slot()));
        assert_eq!(live.state(), self.document);
        Ok(())
    }
}

pub(super) fn capture(f: &mut Fixture) -> TestResult<Vec<HostCapture>> {
    let active = f
        .nav
        .active_path()
        .ok_or("capture needs active host")?
        .to_owned();
    let paths = f.nav.paths().map(ToOwned::to_owned).collect::<Vec<_>>();
    let mut result = Vec::new();
    for path in paths {
        f.nav.registry.activate_text(&path, false)?;
        let host = f.nav.active_host().ok_or("capture host missing")?.clone();
        result.push(HostCapture::new(path, host));
    }
    f.nav.registry.activate_text(&active, false)?;
    Ok(result)
}

pub(super) fn assert_hosts(f: &mut Fixture, saved: &[HostCapture]) -> TestResult {
    let active = f.nav.active_path().map(ToOwned::to_owned);
    let paths = f.nav.paths().map(ToOwned::to_owned).collect::<Vec<_>>();
    for host in saved {
        host.unchanged();
        if paths.contains(&host.path) {
            host.live(f)?;
        }
        assert_eq!(
            std::fs::read_to_string(&host.path)?,
            format!(
                "{} disk",
                host.path.file_name().ok_or("filename")?.to_string_lossy()
            )
        );
    }
    if let Some(path) = active {
        f.nav.registry.activate_text(&path, false)?;
    }
    Ok(())
}
