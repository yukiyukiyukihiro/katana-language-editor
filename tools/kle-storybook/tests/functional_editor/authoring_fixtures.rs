use katana_language_editor::markdown::{MarkdownCodeKind as Kind, MarkdownOperation as Operation};

pub(super) const TEXT: &str = "日本語⭐️";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AuthoringRoute {
    Floating,
    ContextMenu,
    CodeDropdown,
}

pub(super) struct AuthoringCase {
    pub(super) id: &'static str,
    pub(super) operation: Operation,
    pub(super) route: AuthoringRoute,
}

impl AuthoringCase {
    const fn floating(id: &'static str, operation: Operation) -> Self {
        Self {
            id,
            operation,
            route: AuthoringRoute::Floating,
        }
    }

    const fn code(id: &'static str, kind: Kind) -> Self {
        Self {
            id,
            operation: Operation::CodeBlock(kind),
            route: AuthoringRoute::CodeDropdown,
        }
    }

    const fn context(id: &'static str, operation: Operation) -> Self {
        Self {
            id,
            operation,
            route: AuthoringRoute::ContextMenu,
        }
    }
}

// host の catalog を参照せず、route と意味操作の対応を固定する。
pub(super) const CASES: [AuthoringCase; 30] = [
    AuthoringCase::floating("bold", Operation::Bold),
    AuthoringCase::floating("italic", Operation::Italic),
    AuthoringCase::floating("strikethrough", Operation::Strikethrough),
    AuthoringCase::floating("inline_code", Operation::InlineCode),
    AuthoringCase::floating("heading1", Operation::Heading1),
    AuthoringCase::floating("heading2", Operation::Heading2),
    AuthoringCase::floating("heading3", Operation::Heading3),
    AuthoringCase::floating("bullet_list", Operation::BulletList),
    AuthoringCase::floating("numbered_list", Operation::NumberedList),
    AuthoringCase::floating("blockquote", Operation::Blockquote),
    AuthoringCase::context("horizontal_rule", Operation::HorizontalRule),
    AuthoringCase::context("insert_link", Operation::InsertLink),
    AuthoringCase::context("insert_table", Operation::InsertTable),
    AuthoringCase::code("code_text", Kind::Text),
    AuthoringCase::code("code_markdown", Kind::Markdown),
    AuthoringCase::code("code_bash", Kind::Bash),
    AuthoringCase::code("code_zsh", Kind::Zsh),
    AuthoringCase::code("code_mermaid", Kind::Mermaid),
    AuthoringCase::code("code_drawio", Kind::Drawio),
    AuthoringCase::code("code_plantuml", Kind::Plantuml),
    AuthoringCase::code("code_json", Kind::Json),
    AuthoringCase::code("code_yaml", Kind::Yaml),
    AuthoringCase::code("code_toml", Kind::Toml),
    AuthoringCase::code("code_rust", Kind::Rust),
    AuthoringCase::code("code_typescript", Kind::Typescript),
    AuthoringCase::code("code_javascript", Kind::Javascript),
    AuthoringCase::code("code_python", Kind::Python),
    AuthoringCase::code("code_html", Kind::Html),
    AuthoringCase::code("code_css", Kind::Css),
    AuthoringCase::code("code_sql", Kind::Sql),
];
