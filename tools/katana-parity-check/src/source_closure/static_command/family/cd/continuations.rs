use super::{
    legacy::model::FixedAstSite,
    links::{
        self,
        placement::{guarded, in_arm},
        program,
    },
    model::{CallLink, Continuation, ExpressionKind, NodeKind, SourceProgram},
};

pub(super) mod result;

pub(super) fn derive(
    programs: &[SourceProgram],
    calls: &[CallLink],
) -> Result<Vec<Continuation>, String> {
    result::require(programs, calls)?;
    let mut result = Vec::new();
    for (producer, expression, command) in DIALOGS {
        result.push(dialog(programs, calls, producer, expression, command)?);
    }
    result.push(workspace(programs, calls)?);
    result.push(pending_file(programs, calls)?);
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

fn dialog_condition(
    programs: &[SourceProgram],
    calls: &[CallLink],
) -> Result<FixedAstSite, String> {
    let condition = links::site(
        programs,
        "dialog_update",
        "let Some(path) = self.file_dialog.take_picked() && let Some(action) = self.pending_dialog_action.take()",
        NodeKind::Condition,
    )?;
    guarded(
        program(programs, "dialog_update")?,
        &condition,
        "dialog_dispatch",
        calls,
    )?;
    Ok(condition)
}

fn dialog(
    programs: &[SourceProgram],
    calls: &[CallLink],
    producer: &str,
    expression: &str,
    arm: &str,
) -> Result<Continuation, String> {
    let condition = dialog_condition(programs, calls)?;
    let consumer = links::site(programs, "dialog_dispatch", arm, NodeKind::MatchArm)?;
    let (target, kind) = match producer {
        "primary" | "workspace_result" => ("workspace_wrapper", ExpressionKind::MethodCall),
        "pick_file" | "file_result" => ("file_current", ExpressionKind::Call),
        _ => return Err("unknown dialog producer".into()),
    };
    in_arm(
        program(programs, "dialog_dispatch")?,
        &consumer,
        target,
        calls,
        kind,
    )?;
    Ok(Continuation {
        kind: "deferred_dialog_action_and_path",
        producer: links::site(programs, producer, expression, NodeKind::Expression)?,
        consumer,
        identity_sites: vec![condition],
    })
}

fn workspace(programs: &[SourceProgram], calls: &[CallLink]) -> Result<Continuation, String> {
    let consumer = links::site(
        programs,
        "workspace_poll",
        "Ok((ExplorerLoadType::Open, path, Ok(ws))) => { app.state.workspace.is_loading = false; open::WorkspaceOpenHandlersOps::finish_open_explorer(app, path, ws); true }",
        NodeKind::MatchArm,
    )?;
    in_arm(
        program(programs, "workspace_poll")?,
        &consumer,
        "workspace_finish",
        calls,
        ExpressionKind::Call,
    )?;
    Ok(Continuation {
        kind: "workspace_open_channel_tag_path_and_result",
        producer: links::site(
            programs,
            "workspace_begin",
            "tx.send((ExplorerLoadType::Open, path_clone, result))",
            NodeKind::Expression,
        )?,
        consumer,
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

fn pending_file(programs: &[SourceProgram], calls: &[CallLink]) -> Result<Continuation, String> {
    let condition = links::site(
        programs,
        "workspace_finish",
        "let Some(path) = app.pending_workspace_file_open.take()",
        NodeKind::Condition,
    )?;
    let consumer = links::site(
        programs,
        "workspace_finish",
        "app.handle_select_document(path, true)",
        NodeKind::Expression,
    )?;
    let finish = program(programs, "workspace_finish")?;
    if guarded(finish, &condition, "select_document", calls)? != &consumer {
        return Err("pending workspace file call differs".into());
    }
    Ok(Continuation {
        kind: "temporary_workspace_pending_file",
        producer: links::site(
            programs,
            "file_temporary",
            "app.pending_workspace_file_open = Some(path)",
            NodeKind::Expression,
        )?,
        consumer,
        identity_sites: vec![condition],
    })
}
