use super::{
    WorkspaceProjectionError,
    tabs::{PreparedTabAttachment, RetainedTabSession, TabCatalog},
};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionLease, TabStripProjection,
};
enum ChromeProjection {
    Current(TabStripProjection),
    History(TabCatalog),
}

/// 文書leaseへ所有済みtab stripだけを合成する。statusは文書leaseが所有する。
pub(super) struct WorkspaceChromeLease {
    attachment: PreparedTabAttachment,
    projection: ChromeProjection,
}

impl WorkspaceChromeLease {
    pub(super) fn with_activity(mut self, activity: std::rc::Rc<std::cell::Cell<bool>>) -> Self {
        self.attachment.activity = Some(activity);
        self
    }

    pub(super) fn normal(
        attachment: PreparedTabAttachment,
        projection: TabStripProjection,
    ) -> Self {
        Self {
            attachment,
            projection: ChromeProjection::Current(projection),
        }
    }

    pub(super) fn capture_history(
        owner: &mut crate::WorkspaceAppOwner,
        stamp: &crate::WorkspaceBindingStamp,
    ) -> Result<Self, WorkspaceProjectionError> {
        RetainedTabSession::capture_history(owner, stamp)
    }

    pub(super) fn compose(
        self,
        base: EguiTextCommandSurfaceHostProjectionLease,
        revision: u64,
        active_dirty: bool,
    ) -> Result<EguiTextCommandSurfaceHostProjectionLease, WorkspaceProjectionError> {
        Ok(base.with_tab_strip(self.tab_strip(revision, active_dirty)?))
    }

    pub(super) fn tab_strip(
        self,
        revision: u64,
        active_dirty: bool,
    ) -> Result<
        katana_ui_core::egui::text_command_surface::TabStripProjectionLease,
        WorkspaceProjectionError,
    > {
        match self.projection {
            ChromeProjection::Current(projection) => {
                Ok(self.attachment.attach(projection, revision))
            }
            ChromeProjection::History(catalog) => {
                self.attachment
                    .attach_history(catalog, revision, active_dirty)
            }
        }
    }

    pub(in crate::workspace_owner::projection) fn history(
        attachment: PreparedTabAttachment,
        catalog: TabCatalog,
    ) -> Self {
        Self {
            attachment,
            projection: ChromeProjection::History(catalog),
        }
    }
}
