use super::{HostError, ScrollSource, SearchNavigationState};
use katana_ui_core::text_surface::{TextSurfaceScrollAlignment, TextSurfaceScrollTarget};

impl SearchNavigationState {
    pub(crate) fn activate_gutter(
        &mut self,
        logical_row: usize,
        edit_revision: u64,
        projection_revision: u64,
    ) -> Result<(), HostError> {
        self.activate_line_jump(logical_row, edit_revision, projection_revision)
    }

    pub(crate) fn activate_line_jump(
        &mut self,
        logical_row: usize,
        edit_revision: u64,
        projection_revision: u64,
    ) -> Result<(), HostError> {
        self.replace(
            TextSurfaceScrollTarget::LogicalRow { logical_row },
            TextSurfaceScrollAlignment::Center,
            ScrollSource::LogicalRow,
        )?;
        self.issued = Some(self.issuance(edit_revision, projection_revision));
        Ok(())
    }
}
