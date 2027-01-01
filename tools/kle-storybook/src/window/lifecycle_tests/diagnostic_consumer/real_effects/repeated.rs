use super::{RawDebugError, RealEffects, StorybookGenericRootForwarder, TestResult, input};
use crate::functional_run::FunctionalRunState;
use kle_storybook_host::ActiveDocumentView;

impl RealEffects {
    pub(super) fn repeat_keyboard_selection(&mut self) -> TestResult {
        self.selection_key(egui::Key::Home, egui::Modifiers::NONE)?;
        let before = self.text_state()?;
        assert_eq!(before.selection.anchor(), before.selection.focus());
        self.selection_key(
            egui::Key::A,
            egui::Modifiers {
                command: true,
                mac_cmd: cfg!(target_os = "macos"),
                ctrl: !cfg!(target_os = "macos"),
                ..egui::Modifiers::NONE
            },
        )?;
        let after = self.text_state()?;
        assert_eq!(after.selection.range(), 0..after.text.len());
        assert_ne!(before.selection, after.selection);
        assert_eq!(before.text, after.text);
        assert_eq!(before.revision, after.revision);
        assert_eq!(
            (before.undo_len, before.redo_len),
            (after.undo_len, after.redo_len)
        );
        assert_eq!(before.dirty, after.dirty);
        Ok(())
    }

    fn selection_key(&mut self, key: egui::Key, modifiers: egui::Modifiers) -> TestResult {
        let mut raw = input();
        raw.events = FunctionalRunState::key(key, modifiers);
        let frame = self.frame(raw)?;
        frame
            .forward_events_once(&mut StorybookGenericRootForwarder::default())
            .map_err(RawDebugError::new)?;
        Ok(())
    }

    fn text_state(&self) -> TestResult<kle_storybook_host::DocumentState> {
        match self.workspace.owner.try_borrow()?.view().active {
            ActiveDocumentView::Text { state, .. } => Ok(state),
            _ => Err("repeated selection requires the active text document".into()),
        }
    }
}
