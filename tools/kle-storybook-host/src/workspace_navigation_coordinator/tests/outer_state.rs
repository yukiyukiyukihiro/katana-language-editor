use crate::{WorkspaceNavigationCoordinator as Coordinator, WorkspaceViewMode as Mode};
use std::path::PathBuf;

#[derive(Debug, PartialEq, Eq)]
pub(super) struct OuterState {
    modal: bool,
    modes: Vec<(PathBuf, Mode)>,
    line: Option<usize>,
}

impl OuterState {
    pub(super) fn capture(coordinator: &Coordinator) -> Self {
        Self {
            modal: coordinator.search_modal_open(),
            modes: coordinator.view_modes.clone(),
            line: coordinator.scroll_to_line(),
        }
    }

    pub(super) fn assert_unchanged(&self, coordinator: &Coordinator) {
        assert_eq!(*self, Self::capture(coordinator));
    }

    pub(super) fn assert_action(&self, coordinator: &Coordinator, line: Option<usize>) {
        let mut expected_modes = self.modes.clone();
        if let Some(target) = line {
            assert_preview_fallback(coordinator, &mut expected_modes);
            assert_eq!(coordinator.scroll_to_line(), Some(target));
        } else {
            assert_eq!(coordinator.scroll_to_line(), self.line);
        }
        assert!(!coordinator.search_modal_open());
        assert_eq!(coordinator.view_modes, expected_modes);
    }
}

fn assert_preview_fallback(coordinator: &Coordinator, modes: &mut Vec<(PathBuf, Mode)>) {
    let Some(path) = coordinator.active_path() else {
        assert_eq!(coordinator.active_view_mode(), Mode::PreviewOnly);
        return;
    };
    if let Some((_, mode)) = modes.iter_mut().find(|(candidate, _)| candidate == path) {
        if *mode == Mode::PreviewOnly {
            *mode = Mode::CodeOnly;
        }
    } else {
        modes.push((path.to_owned(), Mode::CodeOnly));
    }
}
