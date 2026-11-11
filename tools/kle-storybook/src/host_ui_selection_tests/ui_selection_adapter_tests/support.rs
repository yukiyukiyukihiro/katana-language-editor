use super::*;
use katana_language_editor::HostProjectionProvider;
use katana_language_editor_egui::EguiTextCommandSurfaceEditorClosedFrameResult;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionLease, EguiTextCommandSurfaceHostRootFrame,
    EguiTextCommandSurfaceRootEventBatchDispatchError, EguiTextCommandSurfaceRootEventTransport,
    KucOpaqueHostEffectBatch, KucOpaqueHostEffectError, KucRootEventBatchDispatcher,
    KucRootEventBatchForwarder, KucUiSelectionAvailability, KucUiSelectionSnapshot,
};
use katana_ui_core::molecule::command_chrome::{
    CommandChromeSearchEvent, CommandChromeToolbarEvent, FloatingCommandToolbarEvent,
};
use katana_ui_core::molecule::selection::ContextMenuEvent;
use katana_ui_core::text_surface::TextSurfaceEvent;
use serde_json::json;
use std::convert::Infallible;

#[path = "support/frame_results.rs"]
mod frame_results;
#[path = "support/full_selection.rs"]
mod full_selection;
pub(super) use full_selection::capture_full_selection;

const VIEWPORT_WIDTH: f32 = 960.0;
const VIEWPORT_HEIGHT: f32 = 720.0;

pub(super) struct Dispatch;

impl KucRootEventBatchForwarder for Dispatch {
    type Error = EguiTextCommandSurfaceRootEventBatchDispatchError<Infallible>;
    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), Self::Error> {
        transport.dispatch_once(self).map(|_| ())
    }
}

impl KucRootEventBatchDispatcher for Dispatch {
    type Error = Infallible;
    fn dispatch_text_events(&mut self, _: Vec<TextSurfaceEvent>) -> Result<(), Self::Error> {
        Ok(())
    }
    fn dispatch_toolbar_events(
        &mut self,
        _: Vec<CommandChromeToolbarEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
    fn dispatch_floating_events(
        &mut self,
        _: Vec<FloatingCommandToolbarEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
    fn dispatch_search_events(
        &mut self,
        _: Vec<CommandChromeSearchEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
    fn dispatch_context_menu_events(
        &mut self,
        _: Vec<ContextMenuEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
    fn consume_opaque_host_effect_batch(
        &mut self,
        effect: KucOpaqueHostEffectBatch,
    ) -> Result<(), KucOpaqueHostEffectError> {
        effect.consume_once()
    }
}

pub(super) fn context() -> egui::Context {
    egui::Context::default()
}

pub(super) fn set_viewport(input: &mut egui::RawInput) {
    input.screen_rect = Some(egui::Rect::from_min_size(
        egui::Pos2::ZERO,
        egui::vec2(VIEWPORT_WIDTH, VIEWPORT_HEIGHT),
    ));
}

pub(super) fn render_frame<Provider>(
    context: &egui::Context,
    editor: &mut EguiTextCommandSurfaceEditor<Provider>,
    mut input: egui::RawInput,
) -> Result<EguiTextCommandSurfaceHostRootFrame, String>
where
    Provider: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>,
    Provider::Error: std::fmt::Debug,
{
    set_viewport(&mut input);
    let mut frames = Vec::new();
    let mut output = context.run_ui(input, |ui| {
        let result: EguiTextCommandSurfaceEditorClosedFrameResult<
            Provider::Error,
            <Dispatch as KucRootEventBatchForwarder>::Error,
        > = editor.show_with_closed_frame(ui, &mut Dispatch);
        frames.push(
            result
                .map(|(frame, _)| frame)
                .map_err(|error| format!("{error:?}")),
        );
    });
    output.textures_delta.clear();
    frame_results::finish(frames, output.platform_output.num_completed_passes)
}

pub(super) fn selection<Provider>(
    context: &egui::Context,
    editor: &mut EguiTextCommandSurfaceEditor<Provider>,
) -> Result<EguiTextCommandSurfaceHostRootFrame, String>
where
    Provider: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>,
    Provider::Error: std::fmt::Debug,
{
    let first = render_frame(context, editor, egui::RawInput::default())?;
    let mut continuation = first
        .interaction_locator()
        .begin_text_selection()
        .map_err(|error| format!("locator: {error:?}"))?;
    loop {
        let mut input = egui::RawInput::default();
        continuation
            .apply_to_raw_input_once(&mut input)
            .map_err(|error| format!("input: {error:?}"))?;
        let frame = render_frame(context, editor, input)?;
        let Some(next) = continuation
            .advance(frame.interaction_locator())
            .map_err(|error| format!("advance: {error:?}"))?
        else {
            return Ok(frame);
        };
        continuation = next;
    }
}

pub(super) fn capture<Provider>(
    context: &egui::Context,
    editor: &mut EguiTextCommandSurfaceEditor<Provider>,
) -> TestResult<KucUiSelectionSnapshot>
where
    Provider: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>,
    Provider::Error: std::fmt::Debug,
{
    let frame = selection(context, editor).map_err(std::io::Error::other)?;
    let observation = frame.ui_selection_after_input();
    if observation.availability() != KucUiSelectionAvailability::FocusedEditable {
        return Err(format!(
            "final frame was not focused and committed: {:?}",
            observation.availability()
        )
        .into());
    }
    observation
        .snapshot()
        .cloned()
        .ok_or_else(|| "focused snapshot missing".into())
}

pub(super) struct WorkspaceFixture {
    pub owner: WorkspaceAppOwner,
    pub host: FunctionalEditorHost,
    _directory: tempfile::TempDir,
}

pub(super) fn workspace_fixture() -> TestResult<WorkspaceFixture> {
    let directory = tempfile::tempdir()?;
    let host = FunctionalEditorHost::with_document("workspace selection", false)?;
    let settings = json!({"workspace":{"open_tabs":[],"active_tab_idx":null}});
    let global =
        json!({"persisted":[],"histories":[],"open_workspace_tabs":[],"active_workspace":null});
    let owner = WorkspaceAppOwner::new(
        WorkspaceNavigationCoordinator::new(),
        WorkspaceOwnerContext {
            groups: TextTabGroups::new(Vec::new()),
            store: AppGroupStore::new(
                directory.path().join("settings.json"),
                directory.path().join("global.json"),
            ),
            documents: CallerOwnedDocuments::try_from_complete_documents(settings, global)?,
            workspace: WorkspaceSaveInput::default(),
            settings_save_error: None,
            policy: TextAccessPolicy { read_only: false },
        },
    );
    Ok(WorkspaceFixture {
        owner,
        host,
        _directory: directory,
    })
}
