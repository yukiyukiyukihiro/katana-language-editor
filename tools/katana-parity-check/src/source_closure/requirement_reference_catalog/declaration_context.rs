use syn::spanned::Spanned;

use super::model::{Ancestor, AncestorKind, ImplContext, SemanticUnresolved};
use super::source_text::SourceText;

pub(super) fn unresolved_declarations(context: Option<&ImplContext>) -> Vec<SemanticUnresolved> {
    let mut unresolved = vec![
        SemanticUnresolved::TypeAlias,
        SemanticUnresolved::Import,
        SemanticUnresolved::Dispatch,
        SemanticUnresolved::ControlFlow,
        SemanticUnresolved::MacroExpansion,
        SemanticUnresolved::ExecutionEffect,
    ];
    if context.is_some_and(|context| context.generics.is_some()) {
        unresolved.push(SemanticUnresolved::GenericIdentity);
    }
    unresolved
}

pub(in crate::source_closure) fn implementation(
    source: &SourceText<'_>,
    node: &syn::ItemImpl,
) -> Result<ImplContext, String> {
    Ok(ImplContext {
        self_type: source.evidence(node.self_ty.span())?,
        trait_path: node
            .trait_
            .as_ref()
            .map(|(path, _)| source.evidence(path.span()))
            .transpose()?,
        generics: (!node.generics.params.is_empty())
            .then(|| source.evidence(node.generics.span()))
            .transpose()?,
        where_clause: node
            .generics
            .where_clause
            .as_ref()
            .map(|clause| source.evidence(clause.span()))
            .transpose()?,
        negative: node.modifiers.polarity.is_some(),
        evidence: source.evidence(node.span())?,
    })
}

pub(in crate::source_closure) fn owner_paths(
    ancestors: &[Ancestor],
) -> Result<Vec<Vec<String>>, String> {
    let mut paths = vec![Vec::new()];
    for ancestor in ancestors {
        if let Some(context) = &ancestor.impl_context {
            paths = implementation_owner_paths(&paths, context)?;
        } else if ancestor.kind != AncestorKind::Block
            && let Some(name) = &ancestor.name
        {
            append_owner_name(&mut paths, name);
        }
    }
    paths.sort();
    paths.dedup();
    Ok(paths)
}

fn implementation_owner_paths(
    paths: &[Vec<String>],
    context: &ImplContext,
) -> Result<Vec<Vec<String>>, String> {
    let mut bases = Vec::new();
    if let syn::Type::Path(ty) = syn::parse_str::<syn::Type>(&context.self_type.raw)
        .map_err(|error| format!("invalid AST self type: {error}"))?
        && ty.qself.is_none()
    {
        bases.push(path_base(&ty.path));
    }
    if let Some(trait_path) = &context.trait_path {
        let path = syn::parse_str::<syn::Path>(&trait_path.raw)
            .map_err(|error| format!("invalid AST trait path: {error}"))?;
        bases.push(path_base(&path));
    }
    Ok(paths
        .iter()
        .flat_map(|prefix| {
            bases.iter().map(move |base| {
                if base.len() > 1 {
                    return base.clone();
                }
                let mut owner = prefix.clone();
                owner.extend(base.iter().cloned());
                owner
            })
        })
        .collect())
}

fn append_owner_name(paths: &mut [Vec<String>], name: &str) {
    for path in paths {
        path.push(name.to_owned());
    }
}

fn path_base(path: &syn::Path) -> Vec<String> {
    path.segments
        .iter()
        .map(|segment| segment.ident.to_string())
        .collect()
}
