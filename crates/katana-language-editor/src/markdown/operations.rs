use crate::editing::{ByteSelection, DocumentSnapshot, EditTransaction, EditingError};

mod blocks;
mod inline;

pub(super) mod dispatcher {
    use super::{MarkdownOperation, blocks, inline};

    pub(super) fn apply(
        text: &str,
        lo: usize,
        hi: usize,
        operation: MarkdownOperation,
    ) -> (String, usize, usize) {
        match operation {
            MarkdownOperation::Bold => inline::wrap(text, lo, hi, "**", "**", "text"),
            MarkdownOperation::Italic => inline::wrap(text, lo, hi, "*", "*", "text"),
            MarkdownOperation::Strikethrough => inline::wrap(text, lo, hi, "~~", "~~", "text"),
            MarkdownOperation::InlineCode => inline::wrap(text, lo, hi, "`", "`", "text"),
            MarkdownOperation::Heading1 => blocks::prefix_line(text, lo, "# "),
            MarkdownOperation::Heading2 => blocks::prefix_line(text, lo, "## "),
            MarkdownOperation::Heading3 => blocks::prefix_line(text, lo, "### "),
            MarkdownOperation::BulletList => blocks::prefix_lines(text, lo, hi, "- ", false),
            MarkdownOperation::NumberedList => blocks::prefix_lines(text, lo, hi, "1. ", true),
            MarkdownOperation::Blockquote => blocks::prefix_lines(text, lo, hi, "> ", false),
            MarkdownOperation::CodeBlock(kind) => blocks::code(text, lo, hi, kind),
            MarkdownOperation::HorizontalRule => inline::insert(text, lo, "\n---\n"),
            MarkdownOperation::InsertLink => insert_link(text, lo, hi),
            MarkdownOperation::InsertTable => insert_table(text, lo),
        }
    }

    fn insert_link(text: &str, lo: usize, hi: usize) -> (String, usize, usize) {
        if lo == hi {
            inline::insert(text, lo, "[link text](url)")
        } else {
            inline::wrap(text, lo, hi, "[", "](url)", "")
        }
    }

    fn insert_table(text: &str, lo: usize) -> (String, usize, usize) {
        inline::insert(
            text,
            lo,
            "| Header 1 | Header 2 | Header 3 |\n| -------- | -------- | -------- |\n| Cell 1   | Cell 2   | Cell 3   |\n",
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkdownCodeKind {
    Text,
    Markdown,
    Bash,
    Zsh,
    Mermaid,
    Drawio,
    Plantuml,
    Json,
    Yaml,
    Toml,
    Rust,
    Typescript,
    Javascript,
    Python,
    Html,
    Css,
    Sql,
}

impl MarkdownCodeKind {
    pub const fn info_string(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Markdown => "markdown",
            Self::Bash => "bash",
            Self::Zsh => "zsh",
            Self::Mermaid => "mermaid",
            Self::Drawio => "drawio",
            Self::Plantuml => "plantuml",
            Self::Json => "json",
            Self::Yaml => "yaml",
            Self::Toml => "toml",
            Self::Rust => "rust",
            Self::Typescript => "typescript",
            Self::Javascript => "javascript",
            Self::Python => "python",
            Self::Html => "html",
            Self::Css => "css",
            Self::Sql => "sql",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkdownOperation {
    Bold,
    Italic,
    Strikethrough,
    InlineCode,
    Heading1,
    Heading2,
    Heading3,
    BulletList,
    NumberedList,
    Blockquote,
    CodeBlock(MarkdownCodeKind),
    HorizontalRule,
    InsertLink,
    InsertTable,
}

pub struct MarkdownEditor;

impl MarkdownEditor {
    pub fn transform(
        snapshot: &DocumentSnapshot,
        operation: MarkdownOperation,
    ) -> Result<EditTransaction, EditingError> {
        let text = snapshot.text();
        let selection = snapshot.selection().validate(text)?;
        if snapshot.is_read_only() {
            return Err(EditingError::ReadOnly);
        }
        let lo = selection.anchor.min(selection.focus);
        let hi = selection.anchor.max(selection.focus);
        let result = dispatcher::apply(text, lo, hi, operation);
        EditTransaction::new(snapshot, result.0, ByteSelection::new(result.1, result.2))
    }
}
