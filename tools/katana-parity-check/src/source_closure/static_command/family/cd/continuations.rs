use super::{
    links,
    model::{Continuation, NodeKind, SourceProgram},
};

pub(super) fn derive(programs: &[SourceProgram]) -> Result<Vec<Continuation>, String> {
    let mut result = Vec::new();
    for (producer, expression, command) in DIALOGS {
        result.push(dialog(programs, producer, expression, command)?);
    }
    result.push(workspace(programs)?);
    result.push(pending_file(programs)?);
    Ok(result)
}

const DIALOGS: &[(&str, &str, &str)] = &[
    (
        "primary",
        "self.pending_dialog_action = Some(AppAction::PickOpenWorkspace)",
        "AppAction::PickOpenWorkspace => { self.handle_open_explorer(path); }",
    ),
    (
        "workspace_result",
        "self.pending_dialog_action = Some(AppAction::PickOpenWorkspace)",
        "AppAction::PickOpenWorkspace => { self.handle_open_explorer(path); }",
    ),
    (
        "pick_file",
        "self.pending_dialog_action = Some(action)",
        "AppAction::PickOpenFileInCurrentWorkspace => { crate::app::action::FileOpenOps::open_in_current_workspace(self, path); }",
    ),
    (
        "file_result",
        "self.pending_dialog_action = Some(action)",
        "AppAction::PickOpenFileInCurrentWorkspace => { crate::app::action::FileOpenOps::open_in_current_workspace(self, path); }",
    ),
];

fn dialog(
    programs: &[SourceProgram],
    producer: &str,
    expression: &str,
    arm: &str,
) -> Result<Continuation, String> {
    Ok(Continuation {
        kind: "deferred_dialog_action_and_path",
        producer: links::site(programs, producer, expression, NodeKind::Expression)?,
        consumer: links::site(programs, "dialog_dispatch", arm, NodeKind::MatchArm)?,
        identity_sites: vec![links::site(
            programs,
            "dialog_update",
            "let Some(path) = self.file_dialog.take_picked() && let Some(action) = self.pending_dialog_action.take()",
            NodeKind::Condition,
        )?],
    })
}

fn workspace(programs: &[SourceProgram]) -> Result<Continuation, String> {
    Ok(Continuation {
        kind: "workspace_open_channel_tag_path_and_result",
        producer: links::site(
            programs,
            "workspace_begin",
            "tx.send((ExplorerLoadType::Open, path_clone, result))",
            NodeKind::Expression,
        )?,
        consumer: links::site(
            programs,
            "workspace_poll",
            "Ok((ExplorerLoadType::Open, path, Ok(ws))) => { app.state.workspace.is_loading = false; open::WorkspaceOpenHandlersOps::finish_open_explorer(app, path, ws); true }",
            NodeKind::MatchArm,
        )?,
        identity_sites: workspace_identity(programs)?,
    })
}

fn workspace_identity(
    programs: &[SourceProgram],
) -> Result<Vec<super::legacy::model::FixedAstSite>, String> {
    Ok(vec![
        links::site(
            programs,
            "workspace_begin",
            "app.explorer_rx = Some(rx)",
            NodeKind::Expression,
        )?,
        links::site(
            programs,
            "workspace_poll",
            "rx.try_recv()",
            NodeKind::Expression,
        )?,
        links::site(
            programs,
            "workspace_poll",
            "app.explorer_rx = None",
            NodeKind::Expression,
        )?,
    ])
}

fn pending_file(programs: &[SourceProgram]) -> Result<Continuation, String> {
    Ok(Continuation {
        kind: "temporary_workspace_pending_file",
        producer: links::site(
            programs,
            "file_temporary",
            "app.pending_workspace_file_open = Some(path)",
            NodeKind::Expression,
        )?,
        consumer: links::site(
            programs,
            "workspace_finish",
            "app.handle_select_document(path, true)",
            NodeKind::Expression,
        )?,
        identity_sites: vec![links::site(
            programs,
            "workspace_finish",
            "let Some(path) = app.pending_workspace_file_open.take()",
            NodeKind::Condition,
        )?],
    })
}
