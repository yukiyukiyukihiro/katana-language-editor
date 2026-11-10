use crate::host::{HostError, State};
use katana_ui_core::text_surface::TextSurfaceEvent;

pub(super) fn apply(
    state: &mut State,
    event: &TextSurfaceEvent,
    frame_revision: u64,
) -> Result<bool, HostError> {
    match event {
        TextSurfaceEvent::GutterRowActivated { logical_row } => {
            if state.snapshot().revision() == frame_revision {
                state.search_navigation.activate_gutter(
                    *logical_row,
                    frame_revision,
                    state.latest_projection_revision,
                )?;
            }
            Ok(true)
        }
        TextSurfaceEvent::ScrollRequestAcknowledged(_)
        | TextSurfaceEvent::ScrollRequestRejected { .. } => {
            state.search_navigation.settle(event);
            Ok(true)
        }
        _ => Ok(false),
    }
}
