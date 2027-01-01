use super::super::{
    continuations, handlers,
    legacy::ast::only,
    links,
    model::{NodeKind, SourceProgram},
    source::VerifiedPrograms,
};
use super::support::bundle;

#[test]
fn dialog_outcomes_cannot_exchange_owners_or_effects() -> Result<(), String> {
    let bundle = bundle()?;
    let programs = handlers::derive(&VerifiedPrograms::new(&bundle)?)?;
    let calls = links::derive(&programs)?;
    continuations::derive(&programs, &calls)?;
    for id in ["file_result", "workspace_result"] {
        for mutate in [detach_cancel, replace_cancel, detach_pending] {
            let mut changed = programs.clone();
            let program = changed
                .iter_mut()
                .find(|p| p.id == id)
                .ok_or("missing dialog program")?;
            mutate(program)?;
            assert!(continuations::derive(&changed, &calls).is_err(), "{id}");
        }
    }
    Ok(())
}

fn cancel_index(source: &SourceProgram) -> Result<usize, String> {
    let pattern = only(
        links::matching(
            source,
            "crate::shell_ui::NativeDialogResult::Cancelled",
            NodeKind::Pattern,
        )?,
        "cancelled",
    )?;
    pattern
        .parent
        .ok_or_else(|| "missing cancellation arm".into())
}

fn detach_cancel(source: &mut SourceProgram) -> Result<(), String> {
    let index = cancel_index(source)?;
    assert!(source.nodes[index].parent.take().is_some());
    Ok(())
}

fn replace_cancel(source: &mut SourceProgram) -> Result<(), String> {
    let index = cancel_index(source)?;
    let body = source
        .nodes
        .iter_mut()
        .find(|node| node.kind == NodeKind::Expression && node.parent == Some(index))
        .ok_or("cancel body")?;
    assert_eq!(body.raw, "{}");
    body.raw = "{ self.file_dialog.pick_file(); }".into();
    Ok(())
}

fn detach_pending(source: &mut SourceProgram) -> Result<(), String> {
    let index = cancel_index(source)?;
    let pending = source
        .nodes
        .iter_mut()
        .find(|node| {
            node.kind == NodeKind::Expression
                && node.raw.starts_with("self.pending_dialog_action =")
        })
        .ok_or("missing pending action")?;
    assert_ne!(pending.parent.replace(index), Some(index));
    Ok(())
}
