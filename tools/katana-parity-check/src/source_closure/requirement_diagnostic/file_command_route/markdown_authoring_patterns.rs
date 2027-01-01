use std::collections::BTreeMap;

use syn::{Arm, Expr, Pat, spanned::Spanned};

use super::{SourceText, SyntaxEvidence};

const AUTHORING: &str = "MarkdownAuthoringOp";

pub(super) fn operation_variant(text: &str) -> Result<Option<String>, String> {
    let expression = syn::parse_str::<Expr>(text).map_err(|error| error.to_string())?;
    let Expr::Call(call) = expression else {
        return Ok(None);
    };
    let Expr::Path(action) = call.func.as_ref() else {
        return Ok(None);
    };
    if variant(&action.path, "AppAction").as_deref() != Some("AuthorMarkdown") {
        return Ok(None);
    }
    let args = call.args.iter().collect::<Vec<_>>();
    let [argument] = args.as_slice() else {
        return Err("expected one Markdown operation".into());
    };
    let path = match argument {
        Expr::Path(operation) => &operation.path,
        Expr::Call(operation) => match operation.func.as_ref() {
            Expr::Path(path) => &path.path,
            _ => return Err("unsupported Markdown operation constructor".into()),
        },
        _ => return Err("unsupported Markdown operation constructor".into()),
    };
    variant(path, AUTHORING)
        .map(Some)
        .ok_or_else(|| "unqualified Markdown operation".into())
}

fn variant(path: &syn::Path, owner: &str) -> Option<String> {
    let mut segments = path.segments.iter();
    match (segments.next(), segments.next(), segments.next()) {
        (Some(namespace), Some(name), None)
            if path.leading_colon.is_none()
                && namespace.ident == owner
                && namespace.arguments.is_empty()
                && name.arguments.is_empty() =>
        {
            Some(name.ident.to_string())
        }
        _ => None,
    }
}

pub(super) fn operation_arms(
    entries: &[Arm],
    source: &SourceText<'_>,
) -> Result<BTreeMap<String, SyntaxEvidence>, String> {
    let mut arms = BTreeMap::new();
    for arm in entries {
        let operation = arm_variant(arm)?;
        if arms
            .insert(operation, source.evidence(arm.span())?)
            .is_some()
        {
            return Err("duplicate Markdown operation arm".into());
        }
    }
    Ok(arms)
}

fn arm_variant(arm: &syn::Arm) -> Result<String, String> {
    if !arm.attrs.is_empty() {
        return Err("conditional Markdown operation arm".into());
    }
    let path = match &arm.pat {
        Pat::Path(path) => &path.path,
        Pat::TupleStruct(tuple)
            if tuple
                .elems
                .iter()
                .all(|item| matches!(item, Pat::Ident(binding) if binding.subpat.is_none())) =>
        {
            &tuple.path
        }
        _ => return Err("expected unconditional Markdown operation".into()),
    };
    variant(path, AUTHORING).ok_or_else(|| "unqualified Markdown operation arm".into())
}
