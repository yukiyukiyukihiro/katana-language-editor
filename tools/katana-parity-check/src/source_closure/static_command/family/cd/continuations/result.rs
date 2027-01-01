use super::super::{
    legacy::ast::only,
    links::{
        matching,
        placement::{ancestor, contains, in_arm},
        program,
    },
    model::{CallLink, ExpressionKind, NodeKind, ProgramNode, SourceProgram},
};
use crate::source_closure::requirement_diagnostic::file_command_route::shortcut_arbitration::tokens;

pub(in super::super) fn require(
    programs: &[SourceProgram],
    calls: &[CallLink],
) -> Result<(), String> {
    workspace_arms(program(programs, "workspace_result")?, calls)?;
    file_arms(program(programs, "file_result")?, calls)?;
    Ok(())
}

const WORKSPACE_OUTCOMES: usize = 3;
type WorkspaceArms<'a> = [(&'a ProgramNode, &'static str); WORKSPACE_OUTCOMES];

pub(in super::super) fn workspace_arms<'a>(
    workspace: &'a SourceProgram,
    calls: &[CallLink],
) -> Result<WorkspaceArms<'a>, String> {
    let result = require_result(
        workspace,
        "self.pending_dialog_action = Some(AppAction::PickOpenWorkspace)",
        "self.file_dialog.pick_directory()",
    )?;
    in_arm(
        workspace,
        &result.picked.site,
        "workspace_wrapper",
        calls,
        ExpressionKind::MethodCall,
    )?;
    Ok([
        (result.picked, "file.open_workspace.picked"),
        (result.cancelled, "file.open_workspace.cancelled"),
        (result.unavailable, "file.open_workspace.unavailable"),
    ])
}

struct DialogResult<'a> {
    picked: &'a ProgramNode,
    cancelled: &'a ProgramNode,
    unavailable: &'a ProgramNode,
}

const FILE_RESULT_AND_ACTION_ARMS: usize = 4;
type FileArms<'a> = [(&'a ProgramNode, &'static str); FILE_RESULT_AND_ACTION_ARMS];

pub(in super::super) fn file_arms<'a>(
    file: &'a SourceProgram,
    calls: &[CallLink],
) -> Result<FileArms<'a>, String> {
    let result = require_result(
        file,
        "self.pending_dialog_action = Some(action)",
        "self.file_dialog.pick_file()",
    )?;
    let action = match_for(file, "action")?;
    require_parent(file, action, result.picked)?;
    let current = arm(file, "AppAction::PickOpenFileInCurrentWorkspace")?;
    if current.parent != Some(action.id) || !contains(&action.site, &current.site) {
        return Err("file action is not in the picked action match".into());
    }
    in_arm(
        file,
        &current.site,
        "file_current",
        calls,
        ExpressionKind::Call,
    )?;
    Ok([
        (result.picked, "picked"),
        (result.cancelled, "cancelled"),
        (result.unavailable, "unavailable"),
        (current, "current_workspace"),
    ])
}

fn require_result<'a>(
    source: &'a SourceProgram,
    pending: &str,
    fallback: &str,
) -> Result<DialogResult<'a>, String> {
    let owner = match_for(source, "result")?;
    let picked = arm(source, "crate::shell_ui::NativeDialogResult::Picked(path)")?;
    let cancelled = arm(source, "crate::shell_ui::NativeDialogResult::Cancelled")?;
    let unavailable = arm(source, "crate::shell_ui::NativeDialogResult::Unavailable")?;
    if [picked, cancelled, unavailable]
        .iter()
        .any(|arm| arm.parent != Some(owner.id) || !contains(&owner.site, &arm.site))
    {
        return Err("dialog outcomes must share the result match".into());
    }
    /* WHY: 取消時には何も起動せず、代替ダイアログは利用不可の場合にだけ予約する。 */
    require_cancelled(source, cancelled)?;
    require_fallback(source, unavailable, pending, fallback)?;
    Ok(DialogResult {
        picked,
        cancelled,
        unavailable,
    })
}

fn require_cancelled(source: &SourceProgram, cancelled: &ProgramNode) -> Result<(), String> {
    let body = only(
        source
            .nodes
            .iter()
            .filter(|node| node.parent == Some(cancelled.id) && node.kind == NodeKind::Expression)
            .collect(),
        "cancel body",
    )?;
    if !contains(&cancelled.site, &body.site) || tokens(&body.raw)? != tokens("{}")? {
        return Err("dialog cancellation must be empty".into());
    }
    Ok(())
}

fn arm<'a>(source: &'a SourceProgram, pattern: &str) -> Result<&'a ProgramNode, String> {
    let pat = only(
        matching(source, pattern, NodeKind::Pattern)?,
        "dialog outcome pattern",
    )?;
    let arm = ancestor(source, pat, NodeKind::MatchArm)?;
    if pat.parent != Some(arm.id) {
        return Err("nested dialog pattern".into());
    }
    Ok(arm)
}

fn match_for<'a>(source: &'a SourceProgram, name: &str) -> Result<&'a ProgramNode, String> {
    let node = only(
        matching(source, name, NodeKind::Scrutinee)?,
        "dialog scrutinee",
    )?;
    let owner = ancestor(source, node, NodeKind::Expression)?;
    if owner.expression != Some(ExpressionKind::Match)
        || node.parent != Some(owner.id)
        || !contains(&owner.site, &node.site)
    {
        return Err("invalid dialog match".into());
    }
    Ok(owner)
}

fn require_parent(
    source: &SourceProgram,
    node: &ProgramNode,
    expected: &ProgramNode,
) -> Result<(), String> {
    let parent = ancestor(source, node, NodeKind::MatchArm)?;
    if !std::ptr::eq(expected, parent) || !contains(&expected.site, &node.site) {
        return Err("dialog action belongs to a different outcome".into());
    }
    Ok(())
}

fn require_fallback(
    source: &SourceProgram,
    arm: &ProgramNode,
    pending: &str,
    pick: &str,
) -> Result<(), String> {
    let assignment = only(
        matching(source, pending, NodeKind::Expression)?,
        "pending dialog",
    )?;
    let call = only(
        matching(source, pick, NodeKind::Expression)?,
        "dialog fallback",
    )?;
    require_parent(source, assignment, arm)?;
    require_parent(source, call, arm)?;
    if assignment.expression != Some(ExpressionKind::Assignment)
        || call.expression != Some(ExpressionKind::MethodCall)
        || assignment.site.bytes.end > call.site.bytes.start
    {
        return Err("dialog action must precede fallback".into());
    }
    Ok(())
}
