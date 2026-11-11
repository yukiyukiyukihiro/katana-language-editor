use super::visitor::{EdgeVisitor, QualifiedCall, context_imports};
use crate::source_closure::{
    requirement_reference_catalog::{model::Span, source_text::SourceText},
    source_anchor::typed_context::{self, TypedAncestor, TypedAnchor},
};
use syn::visit::Visit;

pub(in crate::source_closure) fn qualified_call_anchors(
    path: &str,
    source: &str,
) -> Result<Vec<TypedAnchor>, String> {
    let syntax = syn::parse_file(source).map_err(|error| format!("{path}: {error}"))?;
    let text = SourceText::new(source, &syntax)?;
    let mut visitor = EdgeVisitor {
        qualified_calls: Some(Vec::new()),
        ..EdgeVisitor::default()
    };
    visitor.reset_file(path, source, context_imports(&syntax));
    visitor.visit_file(&syntax);
    let calls = visitor.qualified_calls.unwrap_or_default();
    if calls.is_empty() {
        return Ok(Vec::new());
    }
    let declarations = typed_context::collect(source)?;
    calls
        .into_iter()
        .map(|call| call_anchor(&text, &declarations, call))
        .collect()
}

fn call_anchor(
    text: &SourceText<'_>,
    declarations: &[TypedAnchor],
    call: QualifiedCall,
) -> Result<TypedAnchor, String> {
    let syntax = text.evidence(call.span)?;
    let owner = containing_function(declarations, &call.owner, &syntax.span)?;
    let mut ancestors = owner.ancestors.clone();
    ancestors.push(TypedAncestor {
        kind: "function".into(),
        name: Some(owner.name.clone()),
        evidence: owner.syntax.clone(),
        impl_context: None,
    });
    Ok(TypedAnchor {
        relation: "external_invocation_candidate".into(),
        kind: "qualified_call".into(),
        name: call.target,
        node_sha256: syntax.sha256.clone(),
        excerpt_sha256: syntax.sha256.clone(),
        syntax,
        ancestors,
        owner_paths: vec![call.owner],
        impl_context: owner.impl_context.clone(),
    })
}

fn containing_function<'a>(
    declarations: &'a [TypedAnchor],
    owner: &[String],
    span: &Span,
) -> Result<&'a TypedAnchor, String> {
    let name = owner.last().ok_or("qualified call has no function owner")?;
    declarations
        .iter()
        .filter(|anchor| {
            &anchor.name == name
                && matches!(
                    anchor.kind.as_str(),
                    "function_declaration" | "test_declaration"
                )
                && anchor.syntax.span.start <= span.start
                && span.end <= anchor.syntax.span.end
        })
        .min_by_key(|anchor| anchor.syntax.span.end - anchor.syntax.span.start)
        .ok_or_else(|| {
            format!(
                "qualified call owner syntax unavailable: {}",
                owner.join("::")
            )
        })
}
