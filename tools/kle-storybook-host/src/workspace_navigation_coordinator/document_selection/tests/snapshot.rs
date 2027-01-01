use super::{
    host_capture::HostCapture,
    support::{Fixture, TestResult},
};
use crate::WorkspaceViewMode;
use crate::text_document_registry::direct_selection::fixture::{Layout, Payload, Records};
use std::{collections::HashSet, path::PathBuf};

pub(super) struct Snapshot {
    layout: Layout,
    hosts: Vec<Option<HostCapture>>,
    modes: Vec<(PathBuf, WorkspaceViewMode)>,
    modal: bool,
    jump: Option<usize>,
    expanded: HashSet<PathBuf>,
    groups: Vec<crate::TextTabGroup>,
}

impl Snapshot {
    pub fn capture(f: &Fixture) -> Self {
        let layout = Records::capture(&f.nav.registry);
        let hosts = layout
            .slots
            .iter()
            .map(|slot| match &slot.payload {
                Payload::Unloaded => None,
                Payload::Text(host) => Some(HostCapture::new(host)),
            })
            .collect();
        Self {
            layout,
            hosts,
            modes: f.nav.view_modes.clone(),
            modal: f.nav.search_modal_open,
            jump: f.nav.scroll_to_line,
            expanded: f.workspace.expanded_directories.clone(),
            groups: f.groups.groups().to_vec(),
        }
    }

    pub fn unchanged(&self, f: &Fixture) -> TestResult {
        self.slots(f, self.layout.slots.len())?;
        let now = Records::capture(&f.nav.registry);
        assert_eq!(now.active, self.layout.active);
        assert_eq!(f.nav.scroll_to_line, self.jump);
        assert_eq!(f.workspace.expanded_directories, self.expanded);
        self.outer(f);
        Ok(())
    }

    pub fn slots(&self, f: &Fixture, count: usize) -> TestResult {
        self.slots_except(f, count, None)
    }

    pub fn slots_except(&self, f: &Fixture, count: usize, replaced: Option<usize>) -> TestResult {
        let now = Records::capture(&f.nav.registry);
        assert_eq!(now.slots.len(), count);
        assert!(count >= self.layout.slots.len());
        assert_eq!(self.hosts.len(), self.layout.slots.len());
        for (index, slot) in self.layout.slots.iter().enumerate() {
            if replaced == Some(index) {
                continue;
            }
            let actual = now.slots.get(index).ok_or("missing slot")?;
            assert_eq!(actual.path.as_os_str(), slot.path.as_os_str());
            assert_eq!(actual.pinned, slot.pinned);
            match (&self.hosts[index], &actual.payload) {
                (Some(host), Payload::Text(actual)) => host.unchanged(actual)?,
                (None, Payload::Unloaded) => (),
                (Some(_host), Payload::Unloaded) => {
                    return Err("payload changed".into());
                }
                (None, Payload::Text(_actual)) => {
                    return Err("payload changed".into());
                }
            }
        }
        assert_raw_recent(&now, &self.layout);
        self.outer(f);
        Ok(())
    }

    pub fn outer(&self, f: &Fixture) {
        assert_eq!(f.nav.view_modes, self.modes);
        assert_eq!(f.nav.search_modal_open, self.modal);
        assert_eq!(f.groups.groups(), self.groups);
    }
}

fn assert_raw_recent(actual: &Layout, expected: &Layout) {
    let values = |layout: &Layout| {
        layout
            .recent
            .iter()
            .map(|(p, pin)| (p.as_os_str().to_owned(), *pin))
            .collect::<Vec<_>>()
    };
    assert_eq!(values(actual), values(expected));
}
