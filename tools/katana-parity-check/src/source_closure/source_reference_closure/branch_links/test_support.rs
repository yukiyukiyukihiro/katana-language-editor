use super::{InvalidEvidence, hash};
use crate::source_closure::{
    artifact_model::BranchRecord, edge_model::ClosureEdge, fingerprint::sha256_hex,
    requirement_reference_catalog::source_text::SourceText, source_anchor::typed_context,
};
use syn::spanned::Spanned;

mod calls;

pub(super) const PATH: &str = "crates/katana-ui/src/app/action/file_open.rs";
pub(super) const TEST: &str = "supported_extensions_include_html_and_binary_documents";
const SYMBOL: &str = "tests::supported_extensions_include_html_and_binary_documents";

pub(super) struct SupportSite {
    span: String,
    raw: String,
    bytes: crate::source_closure::requirement_reference_catalog::model::Span,
    pub(super) proof: String,
}

impl SupportSite {
    pub(super) fn matches(
        &self,
        branch: &BranchRecord,
        edge: &ClosureEdge,
        byte_site: Option<
            &crate::source_closure::requirement_reference_catalog::model::SyntaxEvidence,
        >,
    ) -> bool {
        let Some(byte_site) = byte_site else {
            return false;
        };
        edge.from_file == PATH
            && edge.from_symbol == SYMBOL
            && edge.kind == "for"
            && edge.span == self.span
            && branch.file == PATH
            && branch.symbol == SYMBOL
            && branch.kind == "for"
            && branch.condition == self.raw.trim()
            && branch.source_excerpt_sha256 == sha256_hex(branch.condition.as_bytes())
            && byte_site.span == self.bytes
            && byte_site.raw == self.raw
            && byte_site.sha256 == sha256_hex(self.raw.as_bytes())
    }
}

#[cfg(test)]
pub(super) fn derive(source: &str) -> Result<SupportSite, InvalidEvidence> {
    from_parsed(&super::parsed::ParsedSource::parse(source)?)
}

pub(super) fn from_parsed(
    parsed: &super::parsed::ParsedSource<'_>,
) -> Result<SupportSite, InvalidEvidence> {
    let source = parsed.text();
    let ast = parsed.syntax();
    let module = exact_module(ast)?;
    let test = exact_test(module)?;
    let loop_ = exact_loop(test)?;
    let text = SourceText::new(source, ast)?;
    let evidence = text.evidence(loop_.expr.span())?;
    let owner = typed_owner(source, &text.evidence(test.span())?)?;
    let calls = calls::collect(test, &text)?;
    let proof = hash(&(
        sha256_hex(source.as_bytes()),
        text.evidence(module.span())?,
        text.evidence(test.span())?,
        owner,
        &evidence,
        calls,
    ))?;
    Ok(SupportSite {
        span: native_span(loop_.expr.span()),
        raw: evidence.raw,
        bytes: evidence.span,
        proof,
    })
}

fn native_span(span: proc_macro2::Span) -> String {
    let start = span.start();
    let end = span.end();
    format!(
        "katana:{PATH}:{}:{}-{}:{}",
        start.line, start.column, end.line, end.column
    )
}

fn exact_module(ast: &syn::File) -> Result<&syn::ItemMod, String> {
    let modules = ast
        .items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Mod(module) if module.ident == "tests" => Some(module),
            _ => None,
        })
        .collect::<Vec<_>>();
    let [module] = modules.as_slice() else {
        return Err("test support module missing or ambiguous".into());
    };
    let cfg = module
        .attrs
        .iter()
        .filter(|attribute| attribute.path().is_ident("cfg"))
        .collect::<Vec<_>>();
    let [attribute] = cfg.as_slice() else {
        return Err("test support requires exact cfg(test) owner".into());
    };
    if !attribute
        .parse_args::<syn::Path>()
        .is_ok_and(|path| path.is_ident("test"))
    {
        return Err("test support requires exact cfg(test) owner".into());
    }
    Ok(*module)
}

fn exact_test(module: &syn::ItemMod) -> Result<&syn::ItemFn, String> {
    let (_, items) = module
        .content
        .as_ref()
        .ok_or("test support module is not inline")?;
    let tests = items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Fn(function) if function.sig.ident == TEST => Some(function),
            _ => None,
        })
        .collect::<Vec<_>>();
    let [test] = tests.as_slice() else {
        return Err("test support function missing or ambiguous".into());
    };
    require_test_signature(test)?;
    Ok(*test)
}

fn require_test_signature(test: &syn::ItemFn) -> Result<(), String> {
    let registration = test
        .attrs
        .iter()
        .filter(|attribute| {
            attribute.path().is_ident("test") && matches!(attribute.meta, syn::Meta::Path(_))
        })
        .count();
    if registration != 1
        || !test.sig.inputs.is_empty()
        || !test.sig.generics.params.is_empty()
        || test.sig.asyncness.is_some()
        || matches!(test.sig.safety, syn::Safety::Unsafe(_))
    {
        return Err("test support registration or typed signature differs".into());
    }
    Ok(())
}

fn exact_loop(test: &syn::ItemFn) -> Result<&syn::ExprForLoop, String> {
    let loops = test
        .block
        .stmts
        .iter()
        .filter_map(|statement| match statement {
            syn::Stmt::Expr(syn::Expr::ForLoop(loop_), _) => Some(loop_),
            _ => None,
        })
        .collect::<Vec<_>>();
    match loops.as_slice() {
        [loop_] => Ok(*loop_),
        _ => Err("test support for site missing or ambiguous".into()),
    }
}

fn typed_owner(
    source: &str,
    test: &crate::source_closure::requirement_reference_catalog::model::SyntaxEvidence,
) -> Result<typed_context::TypedAnchor, String> {
    let mut owners = typed_context::collect(source)?
        .into_iter()
        .filter(|owner| {
            owner.kind == "test_declaration"
                && owner.name == TEST
                && owner.syntax == *test
                && owner.ancestors.iter().any(|ancestor| {
                    ancestor.kind == "module" && ancestor.name.as_deref() == Some("tests")
                })
        })
        .collect::<Vec<_>>();
    if owners.len() != 1 {
        return Err("test support typed owner differs".into());
    }
    owners
        .pop()
        .ok_or_else(|| "test support typed owner missing".into())
}
