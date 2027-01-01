use super::{BFixture, Slots, TestResult, expected, helpers, literals, read, six};
use crate::text_document_registry::direct_selection::fixture::Records;
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(super) struct Case {
    pub six: six::Six,
    pub slots: Slots,
    pub queue: Vec<PathBuf>,
}

impl Case {
    pub fn new(f: &mut BFixture) -> TestResult<Self> {
        let six = six::seed(f, false)?;
        Records::active(&mut f.nav.registry, Some(91));
        let queue = vec![f.path("queued.md"), six.paths[3].clone()];
        f.nav.pending_document_loads.extend(queue.clone());
        let slots = Slots::new(f);
        raw(f);
        Ok(Self { six, slots, queue })
    }

    pub fn tabs(&self, order: &[usize], pins: &[bool]) -> Vec<(PathBuf, bool)> {
        assert_eq!(order.len(), pins.len());
        order
            .iter()
            .enumerate()
            .map(|(i, source)| (self.six.paths[*source].clone(), pins[i]))
            .collect()
    }

    pub fn preserved(&self, f: &BFixture, order: &[usize], pins: &[bool]) -> TestResult {
        self.slots.check(f, order, pins, None)?;
        self.slots.recent_unchanged(f);
        self.bytes()
    }

    pub fn bytes(&self) -> TestResult {
        self.six.bytes()?;
        assert_eq!(fs::read(&self.six.paths[5])?, b"disk");
        Ok(())
    }

    pub fn unchanged_queue(&self, f: &BFixture) {
        assert_eq!(helpers::pending(f), self.queue);
    }
}

pub(super) fn raw(f: &BFixture) {
    assert_eq!(Records::capture(&f.nav.registry).active, Some(91));
    assert_eq!(f.nav.active_path(), None);
    assert!(f.nav.active_host().is_none());
    assert_eq!(f.nav.scroll_to_line(), Some(37));
    assert!(f.nav.search_modal_open());
    assert!(f.nav.view_modes.is_empty());
}

pub(super) fn json(
    f: &BFixture,
    tabs: &[(PathBuf, bool)],
    index: usize,
    active: Option<&Path>,
    expanded: &[PathBuf],
) -> TestResult {
    let paths = tabs
        .iter()
        .map(|(path, _pin)| path.clone())
        .collect::<Vec<_>>();
    let settings = expected::settings(&paths, Some(index));
    assert_eq!(f.documents.settings(), settings);
    assert_eq!(read(&f.path("settings/settings.json"))?, settings);
    let global: serde_json::Value = serde_json::from_str(literals::GLOBAL_AFTER)?;
    assert_eq!(f.documents.global(), global);
    assert_eq!(read(&f.path("global/workspace.json"))?, global);
    expected::assert_session(f, expected::session(tabs, active, expanded))?;
    assert_eq!(f.error, None);
    Ok(())
}
