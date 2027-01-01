use super::super::{
    continuations, handlers, links,
    model::{CallLink, NodeKind, SourceProgram},
    source::VerifiedPrograms,
};
use super::support::bundle;

const CALLBACKS: &[(&str, &str)] = &[
    ("dialog_update", "dialog_dispatch"),
    ("dialog_dispatch", "workspace_wrapper"),
    ("dialog_dispatch", "file_current"),
    ("workspace_poll", "workspace_finish"),
    ("workspace_finish", "select_document"),
];

#[test]
fn deferred_handlers_require_their_exact_arm_or_guard() -> Result<(), String> {
    let bundle = bundle()?;
    let sources = VerifiedPrograms::new(&bundle)?;
    let programs = handlers::derive(&sources)?;
    let mut calls = links::derive(&programs)?;
    let edges = continuations::derive(&programs, &calls)?;
    assert_eq!(edges.len(), 6);
    for &(source, target) in CALLBACKS {
        let index = calls
            .iter()
            .position(|call| call.from == source && call.to == target)
            .ok_or("missing callback link")?;
        reject_orphan(&programs, &calls, &calls[index])?;
        reject_duplicate(&programs, &mut calls, index)?;
        let removed = calls.remove(index);
        assert!(
            continuations::derive(&programs, &calls).is_err(),
            "{source}"
        );
        calls.insert(index, removed);
    }
    continuations::derive(&programs, &calls)?;
    Ok(())
}

fn reject_orphan(
    programs: &[SourceProgram],
    calls: &[CallLink],
    link: &CallLink,
) -> Result<(), String> {
    let mut moved = programs.to_vec();
    let source = moved
        .iter_mut()
        .find(|entry| entry.id == link.from)
        .ok_or("source")?;
    let node = source
        .nodes
        .iter_mut()
        .find(|node| node.kind == NodeKind::Expression && node.site == link.call)
        .ok_or("callback expression")?;
    /* WHY: 本文・位置・所有者が同じでも、ガードや arm から外れた呼出しを拒否する。 */
    assert!(node.parent.take().is_some());
    assert!(
        continuations::derive(&moved, calls).is_err(),
        "{}",
        link.from
    );
    Ok(())
}

fn reject_duplicate(
    programs: &[SourceProgram],
    calls: &mut Vec<CallLink>,
    index: usize,
) -> Result<(), String> {
    let link = &calls[index];
    let duplicate = CallLink {
        from: link.from,
        to: link.to,
        call: link.call.clone(),
        arguments: link.arguments.clone(),
    };
    calls.push(duplicate);
    assert!(continuations::derive(programs, calls).is_err());
    calls.pop().ok_or("duplicate disappeared")?;
    Ok(())
}
