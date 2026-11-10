use super::super::*;
use crate::{FilenameEntry, FilenameWorkspace};
use katana_ui_core::egui::text_command_surface::KucDialogTarget;

pub(super) const REVISION: u64 = 3;

pub(super) fn labels() -> FilenameDialogLabels {
    FilenameDialogLabels {
        title: "File search".into(),
        mode: "Filename".into(),
        match_case: "Match case".into(),
        match_word: "Whole word".into(),
        use_regex: "Regular expression".into(),
        controls: katana_ui_core::egui::text_command_surface::KucDialogControls {
            cancel: "Cancel".into(),
            select: "Select".into(),
            search: "Search".into(),
            include: "Include".into(),
            exclude: "Exclude".into(),
            clear_history: "Clear history".into(),
            delete_history: "Delete history".into(),
            empty: "No results".into(),
        },
    }
}

pub(super) fn event(
    target: KucDialogTarget,
) -> katana_ui_core::egui::text_command_surface::SelectionDialogEvent {
    use katana_ui_core::egui::text_command_surface::{
        SelectionDialogEvent, SelectionDialogOperation,
    };
    SelectionDialogEvent {
        revision: REVISION,
        occurrence: 1,
        operation: SelectionDialogOperation::ResultSelected {
            mode: crate::FilenameDialogSession::mode_target(),
            target,
        },
    }
}

pub(super) fn session(workspace: &FilenameWorkspace) -> Result<FilenameDialogSession, String> {
    use katana_ui_core::egui::text_command_surface::{
        SelectionDialogEvent, SelectionDialogOperation,
    };
    let mut session = FilenameDialogSession::default();
    session
        .apply_input_frame(
            &[SelectionDialogEvent {
                revision: REVISION,
                occurrence: 1,
                operation: SelectionDialogOperation::QueryChanged {
                    mode: crate::FilenameDialogSession::mode_target(),
                    value: "md".into(),
                },
            }],
            REVISION,
            Some(workspace),
        )
        .map_err(|error| error.to_string())?;
    Ok(session)
}

pub(super) fn workspace(root: &std::path::Path) -> FilenameWorkspace {
    FilenameWorkspace {
        root: root.to_owned(),
        tree: vec![
            FilenameEntry::File(root.join("日本語⭐️.md")),
            FilenameEntry::File(root.join("日本語⭐️.md")),
            FilenameEntry::File(root.join("other.md")),
        ],
    }
}
