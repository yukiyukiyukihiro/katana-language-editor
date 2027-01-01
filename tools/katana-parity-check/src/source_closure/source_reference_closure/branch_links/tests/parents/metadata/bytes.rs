#![cfg(test)]

use super::super::super::super::source::byte_site::ByteSites;
use super::super::super::{
    assertions,
    fixture::{self, Case},
};
use crate::source_closure::{
    fingerprint::sha256_hex,
    requirement_reference_catalog::{model::SyntaxEvidence, source_text::SourceText},
};
use syn::spanned::Spanned;

pub(super) fn metadata(case: &Case<'_>) -> Result<(), String> {
    let input = &case.reference.branch_links.inputs[fixture::execution(case)?];
    let sites = ByteSites::parse(case.reference.branch_links.checked.file_current_source()?)?;
    let site = sites.get(&input.edge).ok_or("genuine byte site missing")?;
    assert!(checked_site(case, site)?.is_some());
    let mutations: &[fn(&mut SyntaxEvidence)] = &[
        |site| site.span.start += 1,
        |site| site.span.end += 1,
        |site| site.raw.push('x'),
        |site| site.sha256.push('x'),
    ];
    for mutation in mutations {
        fixture::baseline(case)?;
        let mut changed = site.clone();
        mutation(&mut changed);
        assert_ne!(changed, *site);
        assertions::error(checked_site(case, &changed), "FileCurrent")?;
    }
    unicode_adapter(case)
}

fn checked_site(
    case: &Case<'_>,
    site: &SyntaxEvidence,
) -> Result<Option<(String, String)>, String> {
    let input = &case.reference.branch_links.inputs[fixture::execution(case)?];
    let checked = &case.reference.branch_links.checked;
    let source = checked.file_current_source()?;
    checked.file_current_branch_identity(
        &input.branch,
        &input.edge,
        Some(site),
        &sha256_hex(source.as_bytes()),
    )
}

fn unicode_adapter(case: &Case<'_>) -> Result<(), String> {
    /* WHY: 合成sourceでbyte adapterだけを検査し、SDKやnativeの資格は発行しない。 */
    let source = "fn probe(flag:bool){let _=\"かな⭐️\";if flag{return;}}";
    let ast = syn::parse_file(source).map_err(|error| error.to_string())?;
    let span = condition_span(&ast)?;
    let expected = SourceText::new(source, &ast)?.evidence(span)?;
    let mut edge = case.reference.branch_links.inputs[fixture::execution(case)?]
        .edge
        .clone();
    edge.span = native_span(span, 0);
    let sites = ByteSites::parse(source)?;
    assert_eq!(sites.get(&edge), Some(&expected));
    assert_eq!(
        source.get(expected.span.start..expected.span.end),
        Some("flag")
    );
    let original = edge.span.clone();
    edge.span = native_span(span, 1);
    assert_ne!(original, edge.span);
    assert!(
        sites.get(&edge).is_none(),
        "native coordinate shifts must not be repaired"
    );
    Ok(())
}

fn condition_span(ast: &syn::File) -> Result<proc_macro2::Span, String> {
    let function = match &ast.items[0] {
        syn::Item::Fn(function) => function,
        _ => return Err("synthetic function missing".into()),
    };
    function
        .block
        .stmts
        .iter()
        .find_map(|statement| match statement {
            syn::Stmt::Expr(syn::Expr::If(if_), _) => Some(if_.cond.span()),
            _ => None,
        })
        .ok_or_else(|| "synthetic if missing".into())
}

fn native_span(span: proc_macro2::Span, shift: usize) -> String {
    let start = span.start();
    let end = span.end();
    format!(
        "katana:crates/katana-ui/src/app/action/file_open.rs:{}:{}-{}:{}",
        start.line,
        start.column + shift,
        end.line,
        end.column
    )
}
