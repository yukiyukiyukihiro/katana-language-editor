use std::collections::BTreeSet;

use syn::{
    Attribute, Meta, MetaList, Token, punctuated::Punctuated, spanned::Spanned, visit::Visit,
};

use super::ast_resolution::normalize_rust_tokens;
use super::fingerprint::sha256_hex;
use super::operational_cfg_predicate::eval_cfg;

pub(super) struct CfgEdgeRecord {
    pub(super) id: String,
    pub(super) predicate: String,
    pub(super) span: String,
    pub(super) active: bool,
}

impl CfgEdgeRecord {
    pub(super) fn as_line(&self) -> String {
        format!(
            "{}\t{}\t{}\t{}\n",
            if self.active { "active" } else { "inactive" },
            self.id,
            self.predicate,
            self.span
        )
    }
}

pub(super) fn scan_cfg_edges(
    source_path: &str,
    bytes: &[u8],
    cfg_values: &BTreeSet<String>,
) -> Result<Vec<CfgEdgeRecord>, String> {
    let source = std::str::from_utf8(bytes)
        .map_err(|error| format!("KatanA source is not UTF-8: {source_path}: {error}"))?;
    let syntax = syn::parse_file(source)
        .map_err(|error| format!("cannot parse cfg attributes in {source_path}: {error}"))?;
    let mut visitor = CfgAttributeVisitor::default();
    visitor.visit_file(&syntax);
    visitor
        .attributes
        .into_iter()
        .map(|attribute| cfg_edge(source_path, attribute, cfg_values))
        .collect()
}

fn cfg_edge(
    source_path: &str,
    attribute: &Attribute,
    cfg_values: &BTreeSet<String>,
) -> Result<CfgEdgeRecord, String> {
    let start_line = attribute.span().start().line;
    let invalid_predicate =
        |error| format!("unresolved cfg predicate at {source_path}:{start_line}: {error}");
    let predicate = normalized_condition(attribute).map_err(invalid_predicate)?;
    let active = eval_cfg(&predicate, cfg_values).map_err(invalid_predicate)?;
    let span = format!("{source_path}:{start_line}:{}", attribute.span().end().line);
    let id = format!(
        "cfg:{}",
        sha256_hex(format!("{source_path}\0{span}\0{predicate}").as_bytes())
    );
    Ok(CfgEdgeRecord {
        id,
        predicate,
        span,
        active,
    })
}

pub(super) fn normalized_condition(attribute: &Attribute) -> Result<String, String> {
    let (condition, tokens) = attribute_condition(attribute)?;
    validate_condition(&condition)?;
    let predicate = normalize_rust_tokens(&tokens.to_string())
        .ok_or_else(|| "invalid cfg token stream".to_string())?;
    /* WHY: 空cfg集合で構文/演算子arityだけを検査し、この真偽値をOS除外には使わない。 */
    eval_cfg(&predicate, &BTreeSet::new())?;
    Ok(predicate)
}

fn attribute_condition(attribute: &Attribute) -> Result<(Meta, proc_macro2::TokenStream), String> {
    let Meta::List(list) = &attribute.meta else {
        return Err("cfg attribute requires arguments".into());
    };
    if !matches!(&list.delimiter, syn::MacroDelimiter::Paren(_)) {
        return Err("cfg attribute requires parenthesized arguments".into());
    }
    if attribute.path().is_ident("cfg_attr") {
        return cfg_attr_condition(attribute, list);
    }
    let condition = attribute
        .parse_args::<Meta>()
        .map_err(|error| format!("invalid cfg condition: {error}"))?;
    Ok((condition, list.tokens.clone()))
}

fn cfg_attr_condition(
    attribute: &Attribute,
    list: &MetaList,
) -> Result<(Meta, proc_macro2::TokenStream), String> {
    let arguments = attribute
        .parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)
        .map_err(|error| format!("invalid cfg_attr arguments: {error}"))?;
    if arguments.len() < 2 {
        return Err("cfg_attr requires a condition and an attribute".into());
    }
    let condition = arguments
        .into_iter()
        .next()
        .ok_or_else(|| "empty cfg_attr condition".to_string())?;
    let tokens = list
        .tokens
        .clone()
        .into_iter()
        .take_while(|token| {
            !matches!(token, proc_macro2::TokenTree::Punct(punct) if punct.as_char() == ',')
        })
        .collect();
    Ok((condition, tokens))
}

fn validate_condition(condition: &Meta) -> Result<(), String> {
    match condition {
        Meta::List(list) => {
            if !matches!(&list.delimiter, syn::MacroDelimiter::Paren(_))
                || !["all", "any", "not"]
                    .iter()
                    .any(|name| list.path.is_ident(name))
            {
                return Err("unsupported cfg predicate operator".into());
            }
            let terms = list
                .parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)
                .map_err(|error| format!("invalid cfg predicate arguments: {error}"))?;
            for term in terms {
                validate_condition(&term)?;
            }
            Ok(())
        }
        Meta::Path(path) if path.get_ident().is_some() => Ok(()),
        Meta::NameValue(value)
            if value.path.get_ident().is_some()
                && matches!(&value.value, syn::Expr::Lit(literal) if matches!(&literal.lit, syn::Lit::Str(_))) =>
        {
            Ok(())
        }
        _ => Err("unsupported cfg predicate path".into()),
    }
}

#[derive(Default)]
struct CfgAttributeVisitor<'ast> {
    attributes: Vec<&'ast Attribute>,
}

impl<'ast> Visit<'ast> for CfgAttributeVisitor<'ast> {
    fn visit_attribute(&mut self, attribute: &'ast Attribute) {
        if attribute.path().is_ident("cfg") || attribute.path().is_ident("cfg_attr") {
            self.attributes.push(attribute);
        }
    }
}

#[cfg(test)]
#[path = "operational_cfg_tests.rs"]
mod tests;
