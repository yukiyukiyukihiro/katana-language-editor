use super::super::{
    continuations, handlers, links, model::NodeKind, program, source::VerifiedPrograms, specs,
};
use super::support::{Texts, bundle};

#[test]
fn actual_deferred_dialog_worker_and_pending_file_have_six_identity_edges() -> Result<(), String> {
    let bundle = bundle()?;
    let sources = VerifiedPrograms::new(&bundle)?;
    let programs = handlers::derive(&sources)?;
    let edges = continuations::derive(&programs, &links::derive(&programs)?)?;
    assert_eq!(edges.len(), 6);
    for edge in edges {
        assert!(!edge.identity_sites.is_empty());
        assert_ne!(edge.producer.path, "");
        assert_ne!(edge.consumer.path, "");
    }
    Ok(())
}

#[test]
fn each_continuation_producer_consumer_and_identity_site_is_required() -> Result<(), String> {
    let bundle = bundle()?;
    let sources = VerifiedPrograms::new(&bundle)?;
    let programs = handlers::derive(&sources)?;
    let calls = links::derive(&programs)?;
    for edge in continuations::derive(&programs, &calls)? {
        let sites = std::iter::once(&edge.producer)
            .chain(std::iter::once(&edge.consumer))
            .chain(&edge.identity_sites);
        for site in sites {
            let mut missing = programs.clone();
            for program in &mut missing {
                program.nodes.retain(|node| node.site != *site);
            }
            assert!(
                continuations::derive(&missing, &calls).is_err(),
                "{}",
                edge.kind
            );
        }
    }
    Ok(())
}

#[test]
fn altered_channel_tag_path_result_pending_action_or_finish_is_rejected() -> Result<(), String> {
    let bundle = bundle()?;
    for &(id, old, new) in ALTERATIONS {
        let spec = specs::find(id)?;
        let mut text = Texts::from_bundle(&bundle)?;
        program::collect(&text, &spec)?;
        text.replace(spec.path, old, new)?;
        assert!(program::collect(&text, &spec).is_err());
    }
    Ok(())
}

const ALTERATIONS: &[(&str, &str, &str)] = &[
    (
        "workspace_begin",
        "tx.send((ExplorerLoadType::Open, path_clone, result))",
        "tx.send((ExplorerLoadType::Refresh, path_clone, result))",
    ),
    (
        "workspace_begin",
        "tx.send((ExplorerLoadType::Open, path_clone, result))",
        "tx.send((ExplorerLoadType::Open, foreign_path, result))",
    ),
    (
        "workspace_poll",
        "open::WorkspaceOpenHandlersOps::finish_open_explorer(app, path, ws)",
        "foreign::finish_open_explorer(app, path, ws)",
    ),
    (
        "dialog_update",
        "self.pending_dialog_action.take()",
        "self.pending_action.clone()",
    ),
    (
        "file_temporary",
        "app.pending_workspace_file_open = Some(path);",
        "app.pending_workspace_file_open = None;",
    ),
    (
        "workspace_finish",
        "app.pending_workspace_file_open.take()",
        "foreign.take()",
    ),
];

#[test]
fn no_result_arm_or_let_else_return_is_discarded_as_unknown() -> Result<(), String> {
    let bundle = bundle()?;
    for id in [
        "workspace_result",
        "file_result",
        "workspace_poll",
        "restore",
        "save",
    ] {
        reject_return_nodes(&bundle, id)?;
    }
    Ok(())
}

fn reject_return_nodes(
    bundle: &super::super::super::FamilySourceBundle,
    id: &str,
) -> Result<(), String> {
    let texts = Texts::from_bundle(bundle)?;
    let spec = specs::find(id)?;
    let positive = program::collect(&texts, &spec)?;
    let nodes = positive
        .nodes
        .iter()
        .filter(|node| matches!(node.kind, NodeKind::MatchArm | NodeKind::Else))
        .collect::<Vec<_>>();
    assert!(!nodes.is_empty(), "{id}");
    for node in nodes {
        let mut changed = Texts::from_bundle(bundle)?;
        let replacement = if node.kind == NodeKind::MatchArm {
            "_ => { foreign_terminal(); }"
        } else {
            "{ foreign_terminal(); }"
        };
        changed.splice(spec.path, &node.site.bytes, replacement)?;
        assert!(program::collect(&changed, &spec).is_err(), "{id}");
    }
    Ok(())
}
