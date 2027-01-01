use katana_language_editor::markdown::MarkdownCodeKind as KleCode;
use katana_ui::app_action::CodeBlockKind as RefCode;

const CODE_KIND_COUNT: usize = 17;

#[test]
fn info_strings_and_order_match_reference() {
    let kle = [
        (KleCode::Text, "text"),
        (KleCode::Markdown, "markdown"),
        (KleCode::Bash, "bash"),
        (KleCode::Zsh, "zsh"),
        (KleCode::Mermaid, "mermaid"),
        (KleCode::Drawio, "drawio"),
        (KleCode::Plantuml, "plantuml"),
        (KleCode::Json, "json"),
        (KleCode::Yaml, "yaml"),
        (KleCode::Toml, "toml"),
        (KleCode::Rust, "rust"),
        (KleCode::Typescript, "typescript"),
        (KleCode::Javascript, "javascript"),
        (KleCode::Python, "python"),
        (KleCode::Html, "html"),
        (KleCode::Css, "css"),
        (KleCode::Sql, "sql"),
    ];
    let reference = RefCode::all();
    assert_eq!(kle.len(), CODE_KIND_COUNT);
    assert_eq!(reference.len(), CODE_KIND_COUNT);
    for ((kind, info), actual) in kle.into_iter().zip(reference) {
        assert_eq!(kind.info_string(), info);
        assert_eq!(actual.info_string(), info);
    }
}
