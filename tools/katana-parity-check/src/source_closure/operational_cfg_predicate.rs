use std::collections::BTreeSet;

use syn::{Meta, Token, parse::Parser, punctuated::Punctuated};

use super::operational_cfg::CfgEdgeRecord;
use super::operational_input::InactiveCfgEdge;

pub(super) fn classify_cfg_edges(records: &[CfgEdgeRecord]) -> (Vec<String>, Vec<InactiveCfgEdge>) {
    let mut active = records
        .iter()
        .filter(|record| record.active)
        .map(|record| record.id.clone())
        .collect::<Vec<_>>();
    let mut inactive = records
        .iter()
        .filter(|record| !record.active)
        .map(|record| InactiveCfgEdge {
            edge_id: record.id.clone(),
            predicate: record.predicate.clone(),
            span: record.span.clone(),
        })
        .collect::<Vec<_>>();
    active.sort();
    inactive.sort_by(|left, right| left.edge_id.cmp(&right.edge_id));
    (active, inactive)
}

pub(super) fn parse_cfg_values(cfg: &[u8]) -> Result<BTreeSet<String>, String> {
    let text = std::str::from_utf8(cfg)
        .map_err(|error| format!("rustc cfg output is not UTF-8: {error}"))?;
    Ok(text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(String::from)
        .collect())
}

pub(super) fn eval_cfg(predicate: &str, values: &BTreeSet<String>) -> Result<bool, String> {
    let meta = syn::parse_str::<Meta>(predicate)
        .map_err(|error| format!("invalid cfg predicate: {error}"))?;
    eval_cfg_meta(&meta, values)
}

fn eval_cfg_meta(meta: &Meta, values: &BTreeSet<String>) -> Result<bool, String> {
    match meta {
        Meta::Path(path) => path
            .get_ident()
            .map(|ident| values.contains(&ident.to_string()))
            .ok_or_else(|| "cfg path must be a bare identifier".to_string()),
        Meta::NameValue(pair) => eval_cfg_name_value(pair, values),
        Meta::List(list)
            if list.path.is_ident("all")
                || list.path.is_ident("any")
                || list.path.is_ident("not") =>
        {
            eval_cfg_operator(list, values)
        }
        Meta::List(_) => Err("unsupported cfg predicate operator".into()),
    }
}

fn eval_cfg_name_value(
    pair: &syn::MetaNameValue,
    values: &BTreeSet<String>,
) -> Result<bool, String> {
    let Some(key) = pair.path.get_ident() else {
        return Err("cfg key must be a bare identifier".into());
    };
    let syn::Expr::Lit(expression) = &pair.value else {
        return Err("cfg value must be a string literal".into());
    };
    let syn::Lit::Str(value) = &expression.lit else {
        return Err("cfg value must be a string literal".into());
    };
    let value = value.value();
    if value.contains('\n') || value.contains('\r') {
        return Err("cfg string values containing line breaks are unsupported".into());
    }
    /* WHY: rustc --print cfg は解釈済みの値を再エスケープせず引用符で囲む。 */
    Ok(values.contains(&format!("{key}=\"{value}\"")))
}

fn eval_cfg_operator(list: &syn::MetaList, values: &BTreeSet<String>) -> Result<bool, String> {
    if !matches!(&list.delimiter, syn::MacroDelimiter::Paren(_)) {
        return Err("cfg operator requires parentheses".into());
    }
    let terms = Punctuated::<Meta, Token![,]>::parse_terminated
        .parse2(list.tokens.clone())
        .map_err(|error| format!("invalid cfg operator arguments: {error}"))?;
    let states = terms
        .iter()
        .map(|term| eval_cfg_meta(term, values))
        .collect::<Result<Vec<_>, _>>()?;
    if list.path.is_ident("all") {
        Ok(states.into_iter().all(|state| state))
    } else if list.path.is_ident("any") {
        Ok(states.into_iter().any(|state| state))
    } else if states.len() == 1 {
        Ok(!states[0])
    } else {
        Err("not requires exactly one term".into())
    }
}
