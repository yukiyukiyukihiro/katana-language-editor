use katana_language_editor::markdown::{MarkdownCodeKind as KleCode, MarkdownOperation as KleOp};
use katana_ui::app_action::{CodeBlockKind as RefCode, MarkdownAuthoringOp as RefOp};

pub const OPERATION_COUNT: usize = 30;

pub const OPERATION_PAIRS: [(KleOp, RefOp); OPERATION_COUNT] = [
    (KleOp::Bold, RefOp::Bold),
    (KleOp::Italic, RefOp::Italic),
    (KleOp::Strikethrough, RefOp::Strikethrough),
    (KleOp::InlineCode, RefOp::InlineCode),
    (KleOp::Heading1, RefOp::Heading1),
    (KleOp::Heading2, RefOp::Heading2),
    (KleOp::Heading3, RefOp::Heading3),
    (KleOp::BulletList, RefOp::BulletList),
    (KleOp::NumberedList, RefOp::NumberedList),
    (KleOp::Blockquote, RefOp::Blockquote),
    (KleOp::HorizontalRule, RefOp::HorizontalRule),
    (KleOp::InsertLink, RefOp::InsertLink),
    (KleOp::InsertTable, RefOp::InsertTable),
    (
        KleOp::CodeBlock(KleCode::Text),
        RefOp::CodeBlock(RefCode::Text),
    ),
    (
        KleOp::CodeBlock(KleCode::Markdown),
        RefOp::CodeBlock(RefCode::Markdown),
    ),
    (
        KleOp::CodeBlock(KleCode::Bash),
        RefOp::CodeBlock(RefCode::Bash),
    ),
    (
        KleOp::CodeBlock(KleCode::Zsh),
        RefOp::CodeBlock(RefCode::Zsh),
    ),
    (
        KleOp::CodeBlock(KleCode::Mermaid),
        RefOp::CodeBlock(RefCode::Mermaid),
    ),
    (
        KleOp::CodeBlock(KleCode::Drawio),
        RefOp::CodeBlock(RefCode::Drawio),
    ),
    (
        KleOp::CodeBlock(KleCode::Plantuml),
        RefOp::CodeBlock(RefCode::Plantuml),
    ),
    (
        KleOp::CodeBlock(KleCode::Json),
        RefOp::CodeBlock(RefCode::Json),
    ),
    (
        KleOp::CodeBlock(KleCode::Yaml),
        RefOp::CodeBlock(RefCode::Yaml),
    ),
    (
        KleOp::CodeBlock(KleCode::Toml),
        RefOp::CodeBlock(RefCode::Toml),
    ),
    (
        KleOp::CodeBlock(KleCode::Rust),
        RefOp::CodeBlock(RefCode::Rust),
    ),
    (
        KleOp::CodeBlock(KleCode::Typescript),
        RefOp::CodeBlock(RefCode::Typescript),
    ),
    (
        KleOp::CodeBlock(KleCode::Javascript),
        RefOp::CodeBlock(RefCode::Javascript),
    ),
    (
        KleOp::CodeBlock(KleCode::Python),
        RefOp::CodeBlock(RefCode::Python),
    ),
    (
        KleOp::CodeBlock(KleCode::Html),
        RefOp::CodeBlock(RefCode::Html),
    ),
    (
        KleOp::CodeBlock(KleCode::Css),
        RefOp::CodeBlock(RefCode::Css),
    ),
    (
        KleOp::CodeBlock(KleCode::Sql),
        RefOp::CodeBlock(RefCode::Sql),
    ),
];
