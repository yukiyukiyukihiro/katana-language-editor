use syn::{
    Block,
    spanned::Spanned,
    visit::{self, Visit},
};

use super::super::{
    SearchMethod, ShortcutRule, SourceText, fixed_text, rule, tokens, unique_impl_method,
};
use crate::source_closure::requirement_reference_catalog::model::SyntaxEvidence;

use super::expected;

const PREVIEW: &str = "crates/katana-ui/src/preview_pane/section_show/markdown/mod.rs";
const INLINE: &str = "vendor/egui_commonmark_upstream/egui_commonmark/src/parsers/pulldown.rs";
const CODE: &str = "vendor/egui_commonmark_upstream/egui_commonmark_backend/src/misc.rs";
const PREVIEW_REQUIREMENTS: &[&str] = &["search.preview-scroll"];
pub(super) const PREVIEW_METHODS: &[SearchMethod<'static>] = &[
    SearchMethod {
        path: PREVIEW,
        owner: "SectionMarkdownOps",
        implementation_trait: None,
        method: "render_markdown",
        requirements: PREVIEW_REQUIREMENTS,
        statements: expected::VIEWER,
        suffix: false,
    },
    SearchMethod {
        path: INLINE,
        owner: "CommonMarkViewerInternal",
        implementation_trait: None,
        method: "push_inline_text_with_search_highlight",
        requirements: PREVIEW_REQUIREMENTS,
        statements: expected::INLINE,
        suffix: false,
    },
    SearchMethod {
        path: CODE,
        owner: "CodeBlock",
        implementation_trait: None,
        method: "end",
        requirements: PREVIEW_REQUIREMENTS,
        statements: expected::CODE,
        suffix: false,
    },
];

pub(super) fn capture(root: &Path) -> Result<Vec<ShortcutRule>, String> {
    PREVIEW_METHODS
        .iter()
        .map(|spec| capture_preview(spec, &fixed_text(root, spec.path)?))
        .collect()
}

struct CandidateBlocks<'a> {
    width: usize,
    windows: Vec<&'a [syn::Stmt]>,
}

impl<'a> Visit<'a> for CandidateBlocks<'a> {
    fn visit_block(&mut self, block: &'a Block) {
        self.windows.extend(block.stmts.windows(self.width));
        visit::visit_block(self, block);
    }
}

pub(super) fn capture_preview(spec: &SearchMethod<'_>, text: &str) -> Result<ShortcutRule, String> {
    let syntax = syn::parse_file(text).map_err(|error| error.to_string())?;
    let source = SourceText::new(text, &syntax)?;
    let method = unique_impl_method(&syntax, spec.owner, None, spec.method)?;
    let mut blocks = CandidateBlocks {
        width: spec.statements.len(),
        windows: Vec::new(),
    };
    blocks.visit_block(&method.block);
    let mut matches = Vec::new();
    for window in blocks.windows {
        if let Some(evidence) = matching_window(window, &source, spec.statements)? {
            matches.push(evidence);
        }
    }
    let [evidence] = matches.as_mut_slice() else {
        return Err(format!(
            "expected one preview scroll witness in {}",
            spec.method
        ));
    };
    rule(
        spec.path,
        text,
        spec.method,
        std::mem::take(evidence),
        spec.statements,
        spec.requirements,
    )
}

fn matching_window(
    window: &[syn::Stmt],
    source: &SourceText<'_>,
    expected: &[&str],
) -> Result<Option<Vec<SyntaxEvidence>>, String> {
    let mut evidence = Vec::new();
    for (statement, expected) in window.iter().zip(expected) {
        let statement = source.evidence(statement.span())?;
        if tokens(&statement.raw)? != tokens(expected)? {
            return Ok(None);
        }
        evidence.push(statement);
    }
    Ok(Some(evidence))
}
use std::path::Path;
