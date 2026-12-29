use super::*;
use crate::DocumentState;
use katana_ui_core::{
    atom::TextAreaEvent,
    molecule::{
        command_chrome::CommandChromeSearchEvent,
        structured::{SearchControlStripEvent, SearchNavigationDirection},
    },
    text_surface::TextSurfaceEvent,
};

pub(super) struct SearchFile {
    pub(super) host: FunctionalEditorHost,
    path: std::path::PathBuf,
    _directory: tempfile::TempDir,
    before: DocumentState,
    bytes: Vec<u8>,
}

impl SearchFile {
    pub(super) fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("search.md");
        std::fs::write(&path, "original")?;
        let host = FunctionalEditorHost::with_file(&path, false)?;
        Self::edit(&host)?;
        Self::apply(
            &host,
            vec![Self::event(SearchControlStripEvent::SearchQueryChanged(
                "absent".into(),
            ))],
        )?;
        *host.effect_error_slot().borrow_mut() = Some("existing notice".into());
        let before = host.state();
        let bytes = std::fs::read(&path)?;
        Ok(Self {
            host,
            path,
            _directory: directory,
            before,
            bytes,
        })
    }

    pub(super) fn control(&self) -> Result<CommandChromeSearchStrip, &'static str> {
        let shared = self.host.shared();
        let state = shared.borrow();
        let search = state.search.as_ref().ok_or("missing search")?;
        let count = state
            .search_results
            .as_ref()
            .map(|results| results.matches().len());
        let presentation = search.presentation(
            count,
            state.active_match,
            state.snapshot.is_read_only(),
            state.query_focus_request(),
        );
        let mut strip = CommandChromeSearchStrip::new(
            SearchControlStrip::new("search"),
            presentation.value.strings.clone(),
        );
        let _ = strip.synchronize_presentation(presentation.value);
        Ok(strip)
    }

    pub(super) fn unchanged(&self) -> TestResult {
        assert_eq!(self.host.state(), self.before);
        assert_eq!(std::fs::read(&self.path)?, self.bytes);
        assert_eq!(
            self.host.last_effect_error().as_deref(),
            Some("existing notice")
        );
        let shared = self.host.shared();
        let state = shared.borrow();
        assert_eq!(state.saved_revision, 1);
        assert_eq!(state.pending_save_revision, None);
        assert!(!state.storage.has_pending_save());
        Ok(())
    }

    pub(super) fn dispatch_search(
        &self,
        events: Vec<CommandChromeSearchEvent>,
    ) -> Result<(), HostError> {
        Self::apply(&self.host, events)
    }

    pub(super) fn replace_direct(&self, scope: SearchReplaceScope) -> Result<(), HostError> {
        self.dispatch_search(vec![Self::event(
            SearchControlStripEvent::ReplaceRequested {
                scope,
                value: "replacement".into(),
            },
        )])
    }

    pub(super) fn navigate(&self, direction: SearchNavigationDirection) -> Result<(), HostError> {
        self.dispatch_search(vec![Self::event(
            SearchControlStripEvent::SearchNavigationRequested { direction },
        )])
    }

    fn apply(
        host: &FunctionalEditorHost,
        search: Vec<CommandChromeSearchEvent>,
    ) -> Result<(), HostError> {
        let shared = host.shared();
        let state = shared.borrow();
        let revision = state.snapshot.revision();
        let projection = state.latest_projection_revision;
        drop(state);
        HostEffectApplier::apply_batch(
            &shared,
            revision,
            projection,
            EventBatch {
                text: Vec::new(),
                toolbar: Vec::new(),
                search,
            },
        )
    }

    fn event(event: SearchControlStripEvent) -> CommandChromeSearchEvent {
        CommandChromeSearchEvent::Strip { event }
    }

    fn edit(host: &FunctionalEditorHost) -> Result<(), HostError> {
        let shared = host.shared();
        let revision = host.state().revision;
        HostEffectApplier::apply_batch(
            &shared,
            revision,
            0,
            EventBatch {
                text: vec![
                    TextSurfaceEvent::TextArea(TextAreaEvent::Change("dirty text".into())),
                    TextSurfaceEvent::SelectionChanged {
                        selection_start: 0,
                        selection_end: 0,
                    },
                ],
                toolbar: Vec::new(),
                search: Vec::new(),
            },
        )
    }
}
