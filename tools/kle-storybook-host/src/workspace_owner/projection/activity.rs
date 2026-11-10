use super::{WorkspaceEffectScope, WorkspaceLeaseProvider};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceRootEventChildClass, KucRootEventBatchContext,
};
use std::{cell::Cell, rc::Rc};

impl WorkspaceLeaseProvider {
    pub fn reset_prepared_activity(&self) {
        self.activity.set(false);
    }

    pub fn prepared_activity(&self) -> bool {
        self.activity.get()
    }
}

impl WorkspaceEffectScope {
    pub(super) fn with_activity(mut self, activity: Rc<Cell<bool>>) -> Self {
        self.activity = Some(activity);
        self
    }

    pub(crate) fn mark_activity(&self) {
        if let Some(activity) = &self.activity {
            activity.set(true);
        }
    }

    pub(crate) fn observe_transport(&self, context: &KucRootEventBatchContext) {
        if context.source_address_submission_count() > 0
            || context.class_dispatches().iter().any(|item| {
                item.child_class == EguiTextCommandSurfaceRootEventChildClass::GlobalAction
                    && item.event_count > 0
            })
        {
            self.mark_activity();
        }
    }
}
