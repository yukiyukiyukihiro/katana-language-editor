pub(super) const OWNERS: &[(&str, &str)] = &[
    ("ui_root", "eframe::App for KatanaApp::ui"),
    ("primary", "KatanaApp::dispatch_action"),
    ("secondary", "KatanaApp::dispatch_secondary"),
    (
        "close_workspace",
        "KatanaApp::handle_action_close_workspace",
    ),
    (
        "workspace_result",
        "KatanaApp::handle_pick_open_workspace_result",
    ),
    ("pick_file", "KatanaApp::handle_action_pick_open_file"),
    ("file_result", "KatanaApp::handle_pick_open_file_result"),
    ("file_current", "FileOpenOps::open_in_current_workspace"),
    ("file_temporary", "FileOpenOps::open_as_temporary_workspace"),
    ("save", "DocumentOps for KatanaApp::handle_save_document"),
    (
        "select_document",
        "DocumentOps for KatanaApp::handle_select_document",
    ),
    (
        "force_wrapper",
        "DocumentOps for KatanaApp::force_close_document",
    ),
    ("close_document", "KatanaApp::handle_action_close_document"),
    (
        "restore",
        "KatanaApp::handle_action_restore_closed_document",
    ),
    (
        "force_close",
        "DocCloseOps for KatanaApp::force_close_document",
    ),
    (
        "workspace_wrapper",
        "WorkspaceOps for KatanaApp::handle_open_explorer",
    ),
    (
        "poll_wrapper",
        "WorkspaceOps for KatanaApp::poll_explorer_load",
    ),
    (
        "persist_wrapper",
        "WorkspaceOps for KatanaApp::save_workspace_state",
    ),
    (
        "workspace_begin",
        "WorkspaceOpenHandlersOps::handle_open_explorer",
    ),
    (
        "workspace_finish",
        "WorkspaceOpenHandlersOps::finish_open_explorer",
    ),
    ("workspace_poll", "workspace::poll::poll_explorer_load"),
    ("dialog_update", "KatanaApp::update_file_dialog"),
    ("dialog_dispatch", "KatanaApp::handle_file_dialog_action"),
    ("frame", "KatanaApp::poll_and_prepare"),
    ("take", "ActionOps for KatanaApp::take_action"),
    ("process", "ActionOps for KatanaApp::process_action"),
    (
        "session_restore",
        "WorkspaceOpenSessionOps::restore_session_tabs",
    ),
    (
        "session_apply",
        "WorkspaceOpenSessionOps::apply_session_tabs",
    ),
    ("persist", "workspace::manage::save_workspace_state"),
];
