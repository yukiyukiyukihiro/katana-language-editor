use super::{fixture::Fixture, host_state::HostState};
use crate::WorkspaceViewMode;
use std::path::PathBuf;

pub struct Preserved {
    hosts: Vec<HostState>,
    modes: Vec<(PathBuf, WorkspaceViewMode)>,
    search: bool,
    scroll: Option<usize>,
}

impl Preserved {
    pub fn take(f: &Fixture) -> Self {
        Self {
            hosts: f
                .hosts
                .iter()
                .map(|(_, host)| HostState::take(host))
                .collect(),
            modes: f.nav.view_modes.clone(),
            search: f.nav.search_modal_open,
            scroll: f.nav.scroll_to_line,
        }
    }

    pub fn assert(&self, f: &Fixture) {
        for host in &self.hosts {
            host.assert_unchanged();
        }
        assert_eq!(f.nav.view_modes, self.modes);
        assert_eq!(f.nav.search_modal_open, self.search);
        assert_eq!(f.nav.scroll_to_line, self.scroll);
        assert_eq!(
            f.nav
                .registry
                .recently_closed()
                .map(|(p, pin)| (p.to_owned(), pin))
                .collect::<Vec<_>>(),
            vec![(f.path("q"), true), (f.path("q"), false)]
        );
    }
}
