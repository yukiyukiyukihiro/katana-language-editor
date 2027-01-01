use super::super::*;
use super::Editor;

pub(super) struct Prepared {
    pub(super) host: FunctionalEditorHost,
    pub(super) editor: Editor,
    pub(super) context: egui::Context,
    pub(super) initial: katana_ui_core::egui::text_command_surface::KucUiSelectionSnapshot,
    pub(super) before: kle_storybook_host::DocumentState,
    pub(super) directory: tempfile::TempDir,
}

impl Prepared {
    pub(super) fn new(text: &str) -> TestResult<Self> {
        let host = FunctionalEditorHost::with_document(text, false)?;
        let mut editor = editor(&host)?;
        let context = support::context();
        let initial = support::capture_full_selection(&context, &mut editor, &host)?;
        let before = host.state();
        Ok(Self {
            host,
            editor,
            context,
            initial,
            before,
            directory: tempfile::tempdir()?,
        })
    }
}

pub(super) fn editor(host: &FunctionalEditorHost) -> TestResult<Editor> {
    Ok(LeaseProvider::new(host.clone())
        .editor()
        .map_err(debug_error)?)
}

pub(super) fn input(text: &str) -> egui::RawInput {
    let mut input = egui::RawInput {
        events: vec![egui::Event::Text(text.into())],
        ..Default::default()
    };
    support::set_viewport(&mut input);
    input
}

pub(super) fn debug_error(error: impl std::fmt::Debug) -> std::io::Error {
    std::io::Error::other(format!("{error:?}"))
}
