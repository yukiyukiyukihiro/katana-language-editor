use crate::{
    context::ContextProjection,
    host::{FunctionalEditorHost, HostError, State},
    toolbar::ToolbarBuilder,
    workspace_owner::projection::WorkspaceEffectScope,
};
use katana_language_editor::editing::DocumentSnapshot;
use katana_ui_core::{
    atom::{TextArea, TextAreaNewlineKey, TextAreaSubmitKey},
    egui::text_command_surface::{
        EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
        EguiTextCommandSurfacePresentation, EguiTextCommandSurfacePresentationToken,
        TextCommandSurfaceStyle,
    },
    molecule::command_chrome::CommandChromeToolbarPresentation,
    render_model::UiStateId,
    text_surface::{
        TextSurfaceAutomaticGutterPresentation, TextSurfacePresentation, TextSurfaceProps,
        TextSurfaceViewport,
    },
};
use std::{cell::RefCell, rc::Rc};

mod context_capabilities;
mod lease;
mod preview;
mod recovery;
mod route;
use route::Route;

use crate::event_batch::EventBatch;

pub(crate) const ROOT_ID: &str = "kle.storybook.document";
pub(crate) const VIEWPORT_WIDTH: u32 = 960;
pub(crate) const VIEWPORT_HEIGHT: u32 = 720;

pub(crate) struct LeaseFactory<'a> {
    host: &'a FunctionalEditorHost,
}

impl<'a> LeaseFactory<'a> {
    pub(crate) fn new(host: &'a FunctionalEditorHost) -> Self {
        Self { host }
    }

    fn document_state_id(&self) -> UiStateId {
        UiStateId::new(self.host.document_identity.to_string())
    }

    pub(crate) fn issue(
        &self,
        revision: u64,
    ) -> Result<EguiTextCommandSurfaceHostProjectionLease, HostError> {
        self.issue_scoped(revision, None)
    }

    pub(crate) fn issue_scoped(
        &self,
        revision: u64,
        scope: Option<WorkspaceEffectScope>,
    ) -> Result<EguiTextCommandSurfaceHostProjectionLease, HostError> {
        self.issue_route(revision, Route::from(scope))
    }

    pub(crate) fn issue_standalone_stage(
        &self,
        revision: u64,
        queue: std::rc::Weak<crate::history_input::standalone::Queue>,
    ) -> Result<EguiTextCommandSurfaceHostProjectionLease, HostError> {
        self.issue_route(revision, Route::StandaloneStage(queue))
    }

    fn issue_route(
        &self,
        revision: u64,
        route: Route,
    ) -> Result<EguiTextCommandSurfaceHostProjectionLease, HostError> {
        if route.workspace().is_none() {
            self.prepare_standalone(revision)?;
        }
        let state = self.host.shared();
        let current = state
            .try_borrow()
            .map_err(|_| HostError::StateBorrowConflict)?;
        let errors = self.host.effect_error_slot();
        let _notice = errors
            .try_borrow()
            .map_err(|_| HostError::StateBorrowConflict)?;
        let snapshot = current.snapshot().clone();
        let token = self.token(&state, &snapshot, revision)?;
        self.lease(
            Rc::clone(&state),
            token,
            snapshot.revision(),
            revision,
            route,
        )
    }

    fn token(
        &self,
        state: &Rc<RefCell<State>>,
        snapshot: &DocumentSnapshot,
        revision: u64,
    ) -> Result<EguiTextCommandSurfacePresentationToken, HostError> {
        let (search, toolbar) = self.chrome(state, snapshot);
        let decorations = crate::search_decorations::SearchDecorations::for_state(&state.borrow())?;
        let presentation = EguiTextCommandSurfacePresentation {
            text_state_id: Some(self.document_state_id()),
            text: self.text(state, snapshot, decorations.annotations)?,
            toolbar: Some(toolbar),
            floating: Some(crate::floating::FloatingBuilder::new(&state.borrow()).build()),
            search,
            context_menu: Some(ContextProjection::for_state(&state.borrow())),
        };
        let mut style = TextCommandSurfaceStyle::standard()
            .map_err(|error| HostError::Projection(format!("{error:?}")))?;
        style.text_paint.annotation_paints = decorations.paints;
        EguiTextCommandSurfaceHostProjectionEncoder::token(
            revision,
            ROOT_ID.as_bytes().to_vec(),
            presentation,
            style,
        )
        .map_err(|error| HostError::Projection(format!("{error:?}")))
    }

    fn text(
        &self,
        state: &Rc<RefCell<State>>,
        snapshot: &DocumentSnapshot,
        annotations: Vec<katana_ui_core::text_surface::TextSurfaceAnnotation>,
    ) -> Result<TextSurfacePresentation, HostError> {
        let props = TextSurfaceProps::new(
            TextArea::new(ROOT_ID)
                .value(snapshot.text().to_owned())
                .submit_key(TextAreaSubmitKey::Disabled)
                .newline_key(TextAreaNewlineKey::EnterOrShiftEnter),
            Vec::new(),
            TextSurfaceViewport::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT),
        )
        .accessibility_label("KLE functional editor");
        let mut text = TextSurfacePresentation::from_props(&props);
        text.annotations = annotations;
        text.selection_start = snapshot.selection().anchor();
        text.selection_end = snapshot.selection().focus();
        text.readonly = snapshot.is_read_only();
        text.automatic_gutter = Some(TextSurfaceAutomaticGutterPresentation::new());
        text.focus_request = state.borrow().authoring_focus_request();
        text.scroll_request = state.borrow().search_navigation.pending_for(
            snapshot.revision(),
            state.borrow().latest_projection_revision,
        );
        Ok(text)
    }

    fn chrome(
        &self,
        state: &Rc<RefCell<State>>,
        snapshot: &DocumentSnapshot,
    ) -> (
        Option<
            katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceSearchPresentation,
        >,
        CommandChromeToolbarPresentation,
    ) {
        let state = state.borrow();
        let count = state
            .search_results
            .as_ref()
            .map(|results| results.matches().len());
        let search = if state.search_visible {
            state.search.as_ref().map(|item| {
                item.presentation(
                    count,
                    state.active_match,
                    snapshot.is_read_only(),
                    state.query_focus_request(),
                )
            })
        } else {
            None
        };
        (search, ToolbarBuilder::new(&state).build())
    }
}

#[cfg(test)]
#[path = "projection/errors_tests.rs"]
mod errors_tests;

#[cfg(test)]
#[path = "projection/identity_tests.rs"]
mod identity_tests;
