use super::{Activation, TestResult, TextDocumentRegistry, active, edit, history, write};
use crate::FunctionalEditorHost;
use katana_language_editor::editing::ByteSelection;
use std::path::{Path, PathBuf};

const EDITED_SELECTION_END: usize = 5;
const LATER_SELECTION_END: usize = 4;

pub(super) struct LoadedDocuments {
    pub(super) first: PathBuf,
    pub(super) second: PathBuf,
    pub(super) registry: TextDocumentRegistry,
    pub(super) first_host: FunctionalEditorHost,
    pub(super) second_host: FunctionalEditorHost,
}

impl LoadedDocuments {
    pub(super) fn new(root: &Path) -> TestResult<Self> {
        let first = write(root, "first.md", b"alpha")?;
        let second = write(root, "second.md", b"beta")?;
        let mut registry = TextDocumentRegistry::new();
        assert_eq!(registry.activate_text(&first, false)?, Activation::Opened);
        let first_host = active(&registry)?.clone();
        assert_eq!(registry.activate_text(&second, true)?, Activation::Opened);
        let second_host = active(&registry)?.clone();
        Ok(Self {
            first,
            second,
            registry,
            first_host,
            second_host,
        })
    }

    pub(super) fn edited(root: &Path) -> TestResult<Self> {
        let mut loaded = Self::new(root)?;
        loaded.registry.activate_text(&loaded.first, true)?;
        edit(
            &loaded.first_host,
            "edited",
            ByteSelection::new(2, EDITED_SELECTION_END),
        )?;
        edit(
            &loaded.first_host,
            "later",
            ByteSelection::new(1, LATER_SELECTION_END),
        )?;
        history(&loaded.first_host, false)?;
        Ok(loaded)
    }
}
