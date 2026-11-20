use super::super::{
    handlers,
    model::NodeKind,
    program,
    source::{Sources, VerifiedPrograms},
    specs,
};
use super::support::{Texts, bundle};
use crate::source_closure::fingerprint::sha256_hex;

#[test]
fn actual_43_inputs_supply_all_typed_programs_and_exact_statement_bytes() -> Result<(), String> {
    let bundle = bundle()?;
    let sources = VerifiedPrograms::new(&bundle)?;
    let programs = handlers::derive(&sources)?;
    assert_eq!(bundle.files.len(), 43);
    assert_eq!(programs.len(), 29);
    for program in programs {
        assert_eq!(program.typed_owner.syntax.span, program.method.bytes);
        assert!(!program.nodes.is_empty());
        for node in &program.nodes {
            assert_eq!(
                sources
                    .text(&node.site.path)?
                    .get(node.site.bytes.start..node.site.bytes.end),
                Some(node.raw.as_str())
            );
            assert_eq!(sha256_hex(node.raw.as_bytes()), node.site.excerpt_sha256);
            assert!(node.parent.is_none_or(|parent| parent < node.id));
        }
    }
    Ok(())
}

#[test]
fn every_program_rejects_empty_body_and_foreign_signature_at_ast_layer() -> Result<(), String> {
    let bundle = bundle()?;
    for spec in specs::all() {
        let original = Texts::from_bundle(&bundle)?;
        let positive = program::collect(&original, &spec)?;
        for (span, replacement) in [
            (&positive.nodes[0].site.bytes, "{}"),
            (&positive.signature.bytes, "fn foreign()"),
        ] {
            let mut changed = Texts::from_bundle(&bundle)?;
            changed.splice(spec.path, span, replacement)?;
            assert!(program::collect(&changed, &spec).is_err(), "{}", spec.id);
        }
    }
    Ok(())
}

#[test]
fn every_statement_and_nested_condition_is_consumed_not_counted_only() -> Result<(), String> {
    let bundle = bundle()?;
    let mut mutations = 0;
    for spec in specs::all() {
        let original = Texts::from_bundle(&bundle)?;
        let positive = program::collect(&original, &spec)?;
        for node in positive
            .nodes
            .iter()
            .filter(|node| matches!(node.kind, NodeKind::Statement | NodeKind::Condition))
        {
            let mut changed = Texts::from_bundle(&bundle)?;
            let replacement = if node.kind == NodeKind::Statement {
                "let _foreign_statement = ();"
            } else {
                "!true"
            };
            changed.splice(spec.path, &node.site.bytes, replacement)?;
            assert!(
                program::collect(&changed, &spec).is_err(),
                "{}: {}",
                spec.id,
                node.raw
            );
            mutations += 1;
        }
    }
    assert!(mutations > 28);
    Ok(())
}

#[test]
fn generic_conditional_shadow_and_unknown_programs_fail_closed() -> Result<(), String> {
    let bundle = bundle()?;
    let spec = specs::find("close_document")?;
    for (old, new) in [
        ("impl KatanaApp {", "impl<T> KatanaApp {"),
        ("impl KatanaApp {", "impl ForeignApp {"),
        ("impl KatanaApp {", "#[cfg(any())] impl KatanaApp {"),
        (
            "pub(super) fn handle_action_close_document",
            "#[cfg(any())] pub(super) fn handle_action_close_document",
        ),
        (
            "fn handle_action_close_document",
            "async fn handle_action_close_document",
        ),
    ] {
        let mut sources = Texts::from_bundle(&bundle)?;
        program::collect(&sources, &spec)?;
        sources.replace(spec.path, old, new)?;
        assert!(program::collect(&sources, &spec).is_err());
    }
    assert!(specs::find("unreviewed_program").is_err());
    Ok(())
}
