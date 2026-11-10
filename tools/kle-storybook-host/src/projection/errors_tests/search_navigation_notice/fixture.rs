use super::{EventBatch, TestResult};
use crate::{
    DocumentState, FunctionalEditorHost, HostError, StorageError, projection::LeaseFactory,
};
use katana_ui_core::{
    atom::TextAreaEvent,
    egui::text_command_surface::KucOpaqueHostEffectBatch,
    molecule::{
        command_chrome::{CommandChromeSearchEvent, CommandChromeToolbarEvent},
        structured::{SearchControlStripEvent as Strip, SearchNavigationDirection},
    },
    text_surface::{TextSurfaceEvent, TextSurfaceScrollTarget},
};
use std::{fs, path::PathBuf};

const INITIAL: &str = "alpha / alpha / alpha";
const FOREIGN: &str = "external document";

pub(super) struct NoticeFixture {
    pub(super) host: FunctionalEditorHost,
    path: PathBuf,
    _directory: tempfile::TempDir,
}

impl NoticeFixture {
    pub(super) fn new() -> TestResult<Self> {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("document.md");
        fs::write(&path, INITIAL)?;
        let fixture = Self {
            host: FunctionalEditorHost::with_file(&path, false)?,
            path,
            _directory: directory,
        };
        fixture.edit("alpha / alpha / alpha\n")?;
        let mut batch = Self::empty_batch();
        batch.search.push(CommandChromeSearchEvent::Strip {
            event: Strip::SearchQueryChanged("alpha".into()),
        });
        batch.toolbar.push(Self::command("search"));
        fixture.dispatch(batch)?;
        Ok(fixture)
    }

    pub(super) fn edit(&self, text: &str) -> TestResult {
        let mut batch = Self::empty_batch();
        batch.text = vec![
            TextSurfaceEvent::TextArea(TextAreaEvent::Change(text.into())),
            TextSurfaceEvent::SelectionChanged {
                selection_start: text.len(),
                selection_end: text.len(),
            },
        ];
        self.dispatch(batch)
    }

    pub(super) fn effect(&self, batch: EventBatch) -> KucOpaqueHostEffectBatch {
        let shared = self.host.shared();
        let state = shared.borrow();
        LeaseFactory::batch_effect(
            self.host.shared(),
            self.host.effect_error_slot(),
            state.snapshot.revision(),
            state.latest_projection_revision,
            batch,
        )
    }

    pub(super) fn dispatch(&self, batch: EventBatch) -> TestResult {
        self.effect(batch)
            .consume_once()
            .map_err(|error| std::io::Error::other(format!("{error:?}")))?;
        Ok(())
    }

    pub(super) fn reject_save(&self) -> TestResult<String> {
        let before = self.host.state();
        fs::write(&self.path, FOREIGN)?;
        let mut batch = Self::empty_batch();
        batch.toolbar.push(Self::command("save"));
        self.dispatch(batch)?;
        let expected = HostError::Storage(StorageError::ExternalChange {
            path: fs::canonicalize(&self.path)?,
        })
        .to_string();
        assert_eq!(
            self.host.last_effect_error().as_deref(),
            Some(expected.as_str())
        );
        self.assert_preserved(&before)?;
        self.assert_status(&expected);
        Ok(expected)
    }

    pub(super) fn assert_preserved(&self, before: &DocumentState) -> TestResult {
        assert_eq!(&self.host.state(), before);
        assert_eq!(fs::read_to_string(&self.path)?, FOREIGN);
        let shared = self.host.shared();
        let state = shared.borrow();
        assert!(state.is_dirty());
        assert_eq!(state.saved_revision, 1);
        assert_eq!(state.pending_save_revision, None);
        assert!(!state.storage.has_pending_save());
        Ok(())
    }

    pub(super) fn assert_status(&self, message: &str) {
        let notice = self.host.last_effect_error();
        let status = crate::status::StatusProjection::for_document(
            self.host.state().dirty,
            notice.as_deref(),
        );
        let labels: Vec<_> = status
            .segments()
            .iter()
            .map(|segment| segment.accessibility_label_text())
            .collect();
        let expected = format!("Status message: {message}");
        assert_eq!(labels, [expected.as_str(), "Unsaved changes"]);
    }

    pub(super) fn assert_navigation(
        &self,
        index: usize,
        range: std::ops::Range<usize>,
    ) -> TestResult {
        let shared = self.host.shared();
        let state = shared.borrow();
        assert_eq!(state.active_match, Some(index));
        let request = state
            .search_navigation
            .pending()
            .ok_or("missing scroll request")?;
        assert_eq!(
            request.target,
            TextSurfaceScrollTarget::ByteRange {
                byte_start: range.start,
                byte_end: range.end,
            }
        );
        Ok(())
    }

    pub(super) fn assert_no_navigation(&self) {
        let shared = self.host.shared();
        let state = shared.borrow();
        assert_eq!(state.active_match, Some(0));
        assert!(state.search_navigation.pending().is_none());
    }

    pub(super) fn navigation(direction: SearchNavigationDirection) -> EventBatch {
        let mut batch = Self::empty_batch();
        batch.search.push(CommandChromeSearchEvent::Strip {
            event: Strip::SearchNavigationRequested { direction },
        });
        batch
    }

    pub(super) fn empty_batch() -> EventBatch {
        EventBatch {
            text: Vec::new(),
            toolbar: Vec::new(),
            search: Vec::new(),
        }
    }

    pub(super) fn command(id: &str) -> CommandChromeToolbarEvent {
        CommandChromeToolbarEvent::CommandActivated {
            action_id: id.into(),
        }
    }
}
