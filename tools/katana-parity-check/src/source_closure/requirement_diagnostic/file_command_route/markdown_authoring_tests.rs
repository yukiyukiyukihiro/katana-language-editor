use super::{APPLY, HANDLER, OPERATION_COUNT, apply_operations, capture, fixed_text, handler};
use crate::source_closure::{
    fixed_reference::fixed_reference_root,
    requirement_diagnostic::file_command_route::{INVENTORY, inventory},
};

#[test]
fn binds_all_markdown_commands_to_operations_and_preserves_code_block_kind() -> Result<(), String> {
    let root = fixed_reference_root()?;
    let inventory =
        inventory::capture(&fixed_text(root, INVENTORY)?, |path| fixed_text(root, path))?;
    let routes = capture(root, &inventory)?;
    assert_eq!(routes.operations.len(), OPERATION_COUNT);
    let code = routes
        .operations
        .iter()
        .find(|op| op.command_id == "edit.code_block")
        .ok_or("missing code block command")?;
    assert!(code.constructor.contains("CodeBlockKind::Text"));
    assert!(code.transformation.raw.contains("Self::apply_code_block"));
    Ok(())
}

#[test]
fn rejects_read_only_guard_loss_and_conditional_operation_arm() -> Result<(), String> {
    let root = fixed_reference_root()?;
    let author = fixed_text(root, HANDLER)?;
    let guard = "if doc.is_reference";
    assert!(author.contains(guard));
    assert!(handler(&author.replacen(guard, "if !doc.is_reference", 1)).is_err());
    let apply = fixed_text(root, APPLY)?;
    let arm = "MarkdownAuthoringOp::Bold =>";
    assert!(apply.contains(arm));
    assert!(
        apply_operations(&apply.replacen(arm, "MarkdownAuthoringOp::Bold if false =>", 1)).is_err()
    );
    Ok(())
}
