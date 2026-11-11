use super::model::{Span, SyntaxEvidence};
use crate::source_closure::fingerprint::sha256_hex;

pub(in crate::source_closure) struct SourceText<'a> {
    original: &'a str,
    source_offset: usize,
}

impl<'a> SourceText<'a> {
    pub(in crate::source_closure) fn new(
        original: &'a str,
        syntax: &syn::File,
    ) -> Result<Self, String> {
        const BOM: &str = "\u{feff}";
        let bom_len = if original.starts_with(BOM) {
            BOM.len()
        } else {
            0
        };
        /* WHY: syn は shebang の LF を残すため、解析済み文字列の長さだけを戻す。 */
        let source_offset = bom_len
            .checked_add(syntax.shebang.as_ref().map_or(0, String::len))
            .ok_or("AST source prefix offset overflow")?;
        original
            .get(source_offset..)
            .ok_or("AST source prefix is outside original UTF-8 bytes")?;
        Ok(Self {
            original,
            source_offset,
        })
    }

    pub(in crate::source_closure) fn evidence(
        &self,
        span: proc_macro2::Span,
    ) -> Result<SyntaxEvidence, String> {
        let range = span.byte_range();
        let start = self
            .source_offset
            .checked_add(range.start)
            .ok_or("AST span start offset overflow")?;
        let end = self
            .source_offset
            .checked_add(range.end)
            .ok_or("AST span end offset overflow")?;
        let raw = self
            .original
            .get(start..end)
            .ok_or("AST span is outside original UTF-8 bytes")?;
        Ok(SyntaxEvidence {
            raw: raw.into(),
            sha256: sha256_hex(raw.as_bytes()),
            span: Span { start, end },
        })
    }
}
