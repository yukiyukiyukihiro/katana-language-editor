use super::super::super::specs::FileCommandKey;

pub(super) struct Rule {
    pub(super) key: FileCommandKey,
    pub(super) id: &'static str,
    pub(super) variant: &'static str,
    pub(super) primary: bool,
    pub(super) arm: &'static str,
    pub(super) programs: &'static [&'static str],
}

pub(super) const RULES: &[Rule] = &[
    Rule { key: FileCommandKey::OpenWorkspace, id: "file.open_workspace",
        variant: "PickOpenWorkspace", primary: true, programs: WORKSPACE,
        arm: "AppAction::PickOpenWorkspace => {
            if crate::shell_ui::ShellUiOps::is_headless() {
                self.pending_dialog_action = Some(AppAction::PickOpenWorkspace);
                self.file_dialog.pick_directory();
            } else {
                self.handle_pick_open_workspace_result(crate::shell_ui::ShellUiOps::open_folder_dialog_result(),);
            }
        }" },
    Rule { key: FileCommandKey::OpenFileCurrent, id: "file.open_file_current_workspace",
        variant: "PickOpenFileInCurrentWorkspace", primary: false, programs: FILE,
        arm: "AppAction::PickOpenFileInCurrentWorkspace | AppAction::PickOpenFileInNewWorkspace => {
            self.handle_action_pick_open_file(action);
        }" },
    Rule { key: FileCommandKey::CloseWorkspace, id: "file.close_workspace",
        variant: "CloseWorkspace", primary: true,
        programs: &["close_workspace", "persist_wrapper", "persist"],
        arm: "AppAction::CloseWorkspace => self.handle_action_close_workspace()," },
    Rule { key: FileCommandKey::Save, id: "file.save", variant: "SaveDocument", primary: true,
        programs: &["save"], arm: "AppAction::SaveDocument => self.handle_save_document()," },
    Rule { key: FileCommandKey::CloseDocument, id: "file.close_document",
        variant: "CloseActiveDocument", primary: true,
        programs: &["close_document", "force_wrapper", "force_close", "persist_wrapper", "persist"],
        arm: "AppAction::CloseActiveDocument => {
            if let Some(idx) = self.state.document.active_doc_idx {
                self.handle_action_close_document(idx);
            }
        }" },
    Rule { key: FileCommandKey::RestoreClosed, id: "file.restore_closed",
        variant: "RestoreClosedDocument", primary: false,
        programs: &["restore", "select_document", "persist_wrapper", "persist"],
        arm: "AppAction::RestoreClosedDocument => self.handle_action_restore_closed_document()," },
];

const WORKSPACE: &[&str] = &[
    "workspace_result",
    "workspace_wrapper",
    "workspace_begin",
    "workspace_finish",
    "poll_wrapper",
    "workspace_poll",
    "dialog_update",
    "dialog_dispatch",
    "frame",
    "session_restore",
    "session_apply",
    "persist_wrapper",
    "persist",
    "select_document",
];
const FILE: &[&str] = &[
    "pick_file",
    "file_result",
    "file_current",
    "file_temporary",
    "select_document",
    "workspace_wrapper",
    "workspace_begin",
    "workspace_finish",
    "poll_wrapper",
    "workspace_poll",
    "dialog_update",
    "dialog_dispatch",
    "frame",
    "session_restore",
    "session_apply",
    "persist_wrapper",
    "persist",
];
