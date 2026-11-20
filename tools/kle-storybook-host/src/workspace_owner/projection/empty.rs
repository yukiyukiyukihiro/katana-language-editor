use super::{WorkspaceEffectScope, WorkspaceProjectionError};
use crate::{
    event_batch::EventBatch,
    projection::{ROOT_ID, VIEWPORT_HEIGHT, VIEWPORT_WIDTH},
};
use katana_ui_core::{
    atom::TextArea,
    egui::text_command_surface::{
        EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
        EguiTextCommandSurfacePresentation, KucRootEventBatchContext, TextCommandSurfaceStyle,
    },
    text_surface::{TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport},
};

pub(super) fn presentation() -> EguiTextCommandSurfacePresentation {
    let props = TextSurfaceProps::new(
        TextArea::new(ROOT_ID),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT),
    );
    let mut text = TextSurfacePresentation::from_props(&props);
    text.readonly = true;
    text.disabled = true;
    text.ime_enabled = false;
    EguiTextCommandSurfacePresentation {
        text_state_id: Some(ROOT_ID.into()),
        text,
        toolbar: None,
        floating: None,
        search: None,
        context_menu: None,
    }
}

pub(super) fn issue(
    revision: u64,
    scope: WorkspaceEffectScope,
) -> Result<EguiTextCommandSurfaceHostProjectionLease, WorkspaceProjectionError> {
    let style = TextCommandSurfaceStyle::standard().map_err(projection_error)?;
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        ROOT_ID.as_bytes().to_vec(),
        presentation(),
        style,
    )
    .map_err(projection_error)?;
    Ok(EguiTextCommandSurfaceHostProjectionLease::new(
        token,
        move |context: KucRootEventBatchContext| {
            scope.observe_transport(&context);
            let events = context.selection_dialog_events().to_vec();
            let batch = EventBatch::from_context(context);
            if !events.is_empty() {
                return Ok(Some(scope.effect_with_dialog(0, batch, events, None)));
            }
            Ok(if batch.is_empty() {
                scope.idle_effect()
            } else {
                Some(scope.effect(0, batch))
            })
        },
    ))
}

fn projection_error(error: impl std::fmt::Debug) -> WorkspaceProjectionError {
    WorkspaceProjectionError::Host(crate::HostError::Projection(format!("{error:?}")))
}
