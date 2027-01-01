use std::collections::BTreeMap;

use syn::{spanned::Spanned, visit::Visit};

use super::super::{REQUIRED, RegistrySyntaxFact, lock::LockPackage};
use super::{archive, definition::DependencyDefinitionVisitor};
use crate::source_closure::{
    fingerprint::sha256_hex,
    requirement_reference_catalog::source_text::SourceText,
    source_anchor::typed_context::{self, TypedAnchor},
};

#[path = "event_filter_definition.rs"]
mod event_filter_definition;

const TEXT_EDIT_BUILDER: &str = "src/widgets/text_edit/builder.rs";
const TEXT_EDIT_TYPE: &str = "TextEdit";

pub(in crate::source_closure::external_ui_dependency) fn collect(
    archive_bytes: &[u8],
    package: &LockPackage,
) -> Result<BTreeMap<String, RegistrySyntaxFact>, String> {
    let mut definitions = BTreeMap::new();
    for (path, bytes) in archive::rust_sources_from_archive(archive_bytes, package)? {
        for (symbol, definition) in file_definitions(&path, &bytes)? {
            if definitions.insert(symbol.clone(), definition).is_some() {
                return Err(format!("ambiguous authenticated egui definition: {symbol}"));
            }
        }
    }
    Ok(definitions)
}

fn file_definitions(path: &str, bytes: &[u8]) -> Result<Vec<(String, RegistrySyntaxFact)>, String> {
    let source = std::str::from_utf8(bytes).map_err(|error| format!("{path}: {error}"))?;
    let syntax = syn::parse_file(source).map_err(|error| format!("{path}: {error}"))?;
    let mut required = required_spans(&syntax)?;
    if let Some(span) = event_filter_definition::matches_span(path, &syntax)? {
        required.push(("EventFilter::matches", span));
    }
    if required.is_empty() && path != TEXT_EDIT_BUILDER {
        return Ok(Vec::new());
    }
    let text = SourceText::new(source, &syntax)?;
    let digest = sha256_hex(bytes);
    let mut definitions = required_definitions(path, source, &text, &digest, required)?;
    if path == TEXT_EDIT_BUILDER
        && let Some(declaration) = text_edit_declaration(&syntax, &text, &digest)?
    {
        definitions.push((TEXT_EDIT_TYPE.into(), declaration));
    }
    Ok(definitions)
}

fn required_definitions(
    path: &str,
    source: &str,
    text: &SourceText<'_>,
    digest: &str,
    required: Vec<(&'static str, proc_macro2::Span)>,
) -> Result<Vec<(String, RegistrySyntaxFact)>, String> {
    if required.is_empty() {
        return Ok(Vec::new());
    }
    let anchors = typed_context::collect(source)?;
    required
        .into_iter()
        .map(|(symbol, span)| {
            let syntax = text.evidence(span)?;
            let anchor = matching_anchor(&anchors, &syntax.span, symbol)?;
            Ok((
                symbol.into(),
                RegistrySyntaxFact {
                    path: format!("egui/{path}"),
                    file_sha256: digest.into(),
                    anchor: anchor.clone(),
                },
            ))
        })
        .collect()
}

fn text_edit_declaration(
    syntax: &syn::File,
    text: &SourceText<'_>,
    digest: &str,
) -> Result<Option<RegistrySyntaxFact>, String> {
    let Some(item) = text_edit_item(syntax)? else {
        return Ok(None);
    };
    let syntax = text.evidence(item.span())?;
    Ok(Some(RegistrySyntaxFact {
        path: format!("egui/{TEXT_EDIT_BUILDER}"),
        file_sha256: digest.into(),
        anchor: TypedAnchor {
            relation: "reference_candidate".into(),
            kind: "struct_declaration".into(),
            name: TEXT_EDIT_TYPE.into(),
            node_sha256: syntax.sha256.clone(),
            excerpt_sha256: syntax.sha256.clone(),
            syntax,
            ancestors: Vec::new(),
            owner_paths: vec![Vec::new()],
            impl_context: None,
        },
    }))
}

fn text_edit_item(syntax: &syn::File) -> Result<Option<&syn::ItemStruct>, String> {
    let mut declarations = syntax.items.iter().filter_map(|item| match item {
        syn::Item::Struct(item)
            if item.ident == TEXT_EDIT_TYPE && matches!(item.vis, syn::Visibility::Public(_)) =>
        {
            Some(item)
        }
        _ => None,
    });
    let item = declarations.next();
    if declarations.next().is_some() {
        return Err("ambiguous authenticated egui definition: TextEdit".into());
    }
    Ok(item)
}

fn required_spans(syntax: &syn::File) -> Result<Vec<(&'static str, proc_macro2::Span)>, String> {
    let mut visitor = DependencyDefinitionVisitor::default();
    visitor.visit_file(syntax);
    if let Some(symbol) = visitor.duplicate_required.first() {
        return Err(format!("ambiguous authenticated egui definition: {symbol}"));
    }
    Ok(REQUIRED
        .iter()
        .filter_map(|symbol| visitor.spans.get(*symbol).map(|span| (*symbol, *span)))
        .collect())
}

fn matching_anchor<'a>(
    anchors: &'a [TypedAnchor],
    span: &crate::source_closure::requirement_reference_catalog::model::Span,
    symbol: &str,
) -> Result<&'a TypedAnchor, String> {
    let mut matching = anchors.iter().filter(|anchor| anchor.syntax.span == *span);
    let anchor = matching
        .next()
        .ok_or_else(|| format!("missing typed egui definition: {symbol}"))?;
    if matching.next().is_some() {
        return Err(format!("ambiguous typed egui definition: {symbol}"));
    }
    Ok(anchor)
}

#[cfg(test)]
mod tests {
    use super::{TEXT_EDIT_BUILDER, TEXT_EDIT_TYPE, file_definitions};

    #[test]
    fn text_edit_type_uses_the_public_declaration_at_the_authenticated_module_path()
    -> Result<(), String> {
        let source = b"mod alternate { pub struct TextEdit; }\npub struct TextEdit<'t>(&'t str);";
        let declarations = file_definitions(TEXT_EDIT_BUILDER, source)?;
        let [(symbol, definition)] = declarations.as_slice() else {
            return Err("expected one public TextEdit declaration".into());
        };
        let anchor = &definition.anchor;
        assert_eq!(symbol, TEXT_EDIT_TYPE);
        assert_eq!(anchor.kind, "struct_declaration");
        assert_eq!(anchor.syntax.raw, "pub struct TextEdit<'t>(&'t str);");
        assert!(anchor.ancestors.is_empty());
        assert!(file_definitions("src/unrelated.rs", source)?.is_empty());
        Ok(())
    }

    #[test]
    fn text_edit_type_refuses_ambiguous_public_definitions() {
        let source = b"pub struct TextEdit; pub struct TextEdit;";
        assert!(matches!(
            file_definitions(TEXT_EDIT_BUILDER, source),
            Err(reason) if reason == "ambiguous authenticated egui definition: TextEdit"
        ));
    }
}
