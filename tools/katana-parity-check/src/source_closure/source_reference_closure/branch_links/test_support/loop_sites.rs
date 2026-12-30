use super::{InvalidEvidence, PATH, SYMBOL, hash};
use crate::source_closure::{
    artifact_model::BranchRecord,
    edge_model::ClosureEdge,
    fingerprint::sha256_hex,
    requirement_diagnostic::file_command_route::shortcut_arbitration::tokens,
    requirement_reference_catalog::{model::SyntaxEvidence, source_text::SourceText},
};
use syn::spanned::Spanned;

const EXTENSION_LOOP: &str = r#"for extension in ["pdf", "docx", "xlsx", "pptx"] {
    assert!(extensions.iter().any(|value| value == extension));
    assert!(FileOpenOps::dialog_extensions(&app).iter().any(|value| value == extension));
}"#;

pub(super) fn checked_sites(
    node: &syn::ExprForLoop,
    text: &SourceText<'_>,
    expression: SyntaxEvidence,
    proof: String,
) -> Result<[SupportSite; 2], InvalidEvidence> {
    /* WHY: 反復対象の一致だけでは本体の二つの検査を認証できない。 */
    if tokens(&text.evidence(node.span())?.raw)? != tokens(EXTENSION_LOOP)? {
        return Err("test support extension loop differs".to_owned().into());
    }
    let body = text.evidence(node.body.span())?;
    let body_proof = hash(&("test-extension-loop-body-v1", &proof, &body))?;
    Ok([
        SupportSite {
            kind: "for",
            span: native_span(node.expr.span()),
            syntax: expression,
            proof,
        },
        SupportSite {
            kind: "for_body",
            span: native_span(node.body.span()),
            syntax: body,
            proof: body_proof,
        },
    ])
}

fn native_span(span: proc_macro2::Span) -> String {
    let start = span.start();
    let end = span.end();
    format!(
        "katana:{PATH}:{}:{}-{}:{}",
        start.line, start.column, end.line, end.column
    )
}

pub(in crate::source_closure::source_reference_closure::branch_links) struct SupportSite {
    kind: &'static str,
    span: String,
    syntax: SyntaxEvidence,
    pub(in crate::source_closure::source_reference_closure::branch_links) proof: String,
}

impl SupportSite {
    pub(in crate::source_closure::source_reference_closure::branch_links) fn matches(
        &self,
        branch: &BranchRecord,
        edge: &ClosureEdge,
        byte_site: Option<&SyntaxEvidence>,
    ) -> bool {
        edge.from_file == PATH
            && edge.from_symbol == SYMBOL
            && edge.kind == self.kind
            && edge.span == self.span
            && branch.file == PATH
            && branch.symbol == SYMBOL
            && branch.kind == self.kind
            && branch.condition == self.syntax.raw.trim()
            && branch.source_excerpt_sha256 == sha256_hex(branch.condition.as_bytes())
            && byte_site == Some(&self.syntax)
            && self.syntax.sha256 == sha256_hex(self.syntax.raw.as_bytes())
    }
}
