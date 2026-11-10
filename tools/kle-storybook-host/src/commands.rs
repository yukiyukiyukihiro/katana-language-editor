use katana_language_editor::markdown::{MarkdownCodeKind as K, MarkdownOperation as O};

pub(crate) struct CommandSpec {
    pub(crate) id: &'static str,
    pub(crate) label: &'static str,
    pub(crate) operation: O,
    pub(crate) group: &'static str,
    pub(crate) selection_required: bool,
}

pub(crate) struct CommandCatalog;

const BASIC: [CommandSpec; 14] = [
    spec("bold", "Bold", O::Bold, "inline", true),
    spec("italic", "Italic", O::Italic, "inline", true),
    spec(
        "strikethrough",
        "Strikethrough",
        O::Strikethrough,
        "inline",
        true,
    ),
    spec("inline_code", "Inline code", O::InlineCode, "inline", true),
    spec("heading1", "Heading 1", O::Heading1, "headings", false),
    spec("heading2", "Heading 2", O::Heading2, "headings", false),
    spec("heading3", "Heading 3", O::Heading3, "headings", false),
    spec("bullet_list", "Bullet list", O::BulletList, "lists", false),
    spec(
        "numbered_list",
        "Numbered list",
        O::NumberedList,
        "lists",
        false,
    ),
    spec("blockquote", "Blockquote", O::Blockquote, "lists", false),
    spec(
        "horizontal_rule",
        "Horizontal rule",
        O::HorizontalRule,
        "insert",
        false,
    ),
    spec("insert_link", "Insert link", O::InsertLink, "insert", false),
    spec(
        "insert_table",
        "Insert table",
        O::InsertTable,
        "insert",
        false,
    ),
    spec(
        "code_block",
        "Code block",
        O::CodeBlock(K::Text),
        "code",
        false,
    ),
];

const CODE: [CommandSpec; 17] = [
    spec("code_text", "Text", O::CodeBlock(K::Text), "code", false),
    spec(
        "code_markdown",
        "Markdown",
        O::CodeBlock(K::Markdown),
        "code",
        false,
    ),
    spec("code_bash", "Bash", O::CodeBlock(K::Bash), "code", false),
    spec("code_zsh", "Zsh", O::CodeBlock(K::Zsh), "code", false),
    spec(
        "code_mermaid",
        "Mermaid",
        O::CodeBlock(K::Mermaid),
        "code",
        false,
    ),
    spec(
        "code_drawio",
        "Draw.io",
        O::CodeBlock(K::Drawio),
        "code",
        false,
    ),
    spec(
        "code_plantuml",
        "PlantUML",
        O::CodeBlock(K::Plantuml),
        "code",
        false,
    ),
    spec("code_json", "JSON", O::CodeBlock(K::Json), "code", false),
    spec("code_yaml", "YAML", O::CodeBlock(K::Yaml), "code", false),
    spec("code_toml", "TOML", O::CodeBlock(K::Toml), "code", false),
    spec("code_rust", "Rust", O::CodeBlock(K::Rust), "code", false),
    spec(
        "code_typescript",
        "TypeScript",
        O::CodeBlock(K::Typescript),
        "code",
        false,
    ),
    spec(
        "code_javascript",
        "JavaScript",
        O::CodeBlock(K::Javascript),
        "code",
        false,
    ),
    spec(
        "code_python",
        "Python",
        O::CodeBlock(K::Python),
        "code",
        false,
    ),
    spec("code_html", "HTML", O::CodeBlock(K::Html), "code", false),
    spec("code_css", "CSS", O::CodeBlock(K::Css), "code", false),
    spec("code_sql", "SQL", O::CodeBlock(K::Sql), "code", false),
];

const fn spec(
    id: &'static str,
    label: &'static str,
    operation: O,
    group: &'static str,
    selection_required: bool,
) -> CommandSpec {
    CommandSpec {
        id,
        label,
        operation,
        group,
        selection_required,
    }
}

impl CommandCatalog {
    pub(crate) fn operations() -> &'static [CommandSpec] {
        &BASIC
    }
    pub(crate) fn code_operations() -> &'static [CommandSpec] {
        &CODE
    }

    pub(crate) fn operation(id: &str) -> Option<O> {
        find_operation(&BASIC, id).or_else(|| find_operation(&CODE, id))
    }
}

fn find_operation(commands: &[CommandSpec], id: &str) -> Option<O> {
    commands
        .iter()
        .find(|command| command.id == id)
        .map(|command| command.operation)
}
