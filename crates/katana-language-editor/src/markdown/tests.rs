use super::{MarkdownCodeKind as Kind, MarkdownEditor, MarkdownOperation as Op};
use crate::editing::{ByteSelection, DocumentSnapshot, EditingError};

const TEST_REVISION: u64 = 4;
const CODE_KIND_EXPECTATIONS: [(Kind, &str); 17] = [
    (Kind::Text, "text"),
    (Kind::Markdown, "markdown"),
    (Kind::Bash, "bash"),
    (Kind::Zsh, "zsh"),
    (Kind::Mermaid, "mermaid"),
    (Kind::Drawio, "drawio"),
    (Kind::Plantuml, "plantuml"),
    (Kind::Json, "json"),
    (Kind::Yaml, "yaml"),
    (Kind::Toml, "toml"),
    (Kind::Rust, "rust"),
    (Kind::Typescript, "typescript"),
    (Kind::Javascript, "javascript"),
    (Kind::Python, "python"),
    (Kind::Html, "html"),
    (Kind::Css, "css"),
    (Kind::Sql, "sql"),
];

fn run(
    text: &str,
    anchor: usize,
    focus: usize,
    op: Op,
) -> Result<(String, ByteSelection), EditingError> {
    let snapshot = DocumentSnapshot::new(
        text,
        ByteSelection::new(anchor, focus),
        TEST_REVISION,
        false,
    )?;
    let transaction = MarkdownEditor::transform(&snapshot, op)?;
    let result = transaction.apply(&snapshot)?;
    Ok((result.text().to_owned(), result.selection()))
}

#[test]
fn inline_operations_preserve_unicode_and_reverse_selection() -> Result<(), EditingError> {
    for (op, expected) in [
        (Op::Bold, "**⭐️**"),
        (Op::Italic, "*⭐️*"),
        (Op::Strikethrough, "~~⭐️~~"),
        (Op::InlineCode, "`⭐️`"),
    ] {
        assert_eq!(run("⭐️", 6, 0, op)?.0, expected);
    }
    assert_eq!(
        run("", 0, 0, Op::Bold)?,
        ("**text**".into(), ByteSelection::new(2, 6))
    );
    assert_eq!(run("日本語", 0, 9, Op::InlineCode)?.0, "`日本語`");
    assert_eq!(run("前\n後", 0, 7, Op::Italic)?.0, "*前\n後*");
    Ok(())
}

#[test]
fn all_code_kinds_have_expected_info_strings_and_transform() -> Result<(), EditingError> {
    for expectation in CODE_KIND_EXPECTATIONS {
        assert_code_kind_transform(expectation)?;
    }
    assert_eq!(
        run("", 0, 0, Op::CodeBlock(Kind::Text))?.0,
        "```text\ncode here\n```"
    );
    Ok(())
}

fn assert_code_kind_transform((kind, info): (Kind, &str)) -> Result<(), EditingError> {
    assert_eq!(kind.info_string(), info);
    assert_eq!(
        run("x", 0, 1, Op::CodeBlock(kind))?.0,
        format!("```{info}\nx\n```")
    );
    Ok(())
}

#[test]
fn block_operations_match_line_and_crlf_behavior() -> Result<(), EditingError> {
    assert_eq!(run("a\r\nb\r\n", 3, 4, Op::Heading2)?.0, "a\r\n## b\r\n");
    assert_eq!(run("a\r\nb\r\n", 0, 4, Op::BulletList)?.0, "- a\n- b\r\n");
    assert_eq!(run("a\nb\nc", 0, 3, Op::NumberedList)?.0, "1. a\n2. b\nc");
    assert_eq!(run("a\nb", 2, 2, Op::Blockquote)?.0, "a\n> b");
    assert_eq!(run("", 0, 0, Op::Heading1)?.0, "# ");
    assert_eq!(run("line", 2, 2, Op::Heading3)?.0, "### line");
    Ok(())
}

#[test]
fn insertion_operations_use_exact_templates_and_cursor_positions() -> Result<(), EditingError> {
    assert_eq!(
        run("ab", 1, 1, Op::HorizontalRule)?,
        ("a\n---\nb".into(), ByteSelection::new(6, 6))
    );
    assert_eq!(run("here", 0, 4, Op::InsertLink)?.0, "[here](url)");
    assert_eq!(run("", 0, 0, Op::InsertLink)?.0, "[link text](url)");
    assert_eq!(
        run("", 0, 0, Op::InsertTable)?.0,
        "| Header 1 | Header 2 | Header 3 |\n| -------- | -------- | -------- |\n| Cell 1   | Cell 2   | Cell 3   |\n"
    );
    Ok(())
}

#[test]
fn numbered_list_preserves_reference_selection_and_blank_line_prefix() -> Result<(), EditingError> {
    assert_eq!(
        run("a\nb", 0, 3, Op::NumberedList)?,
        ("1. a\n2. b".into(), ByteSelection::new(3, 9))
    );
    assert_eq!(
        run("", 0, 0, Op::NumberedList)?,
        ("1. ".into(), ByteSelection::new(3, 3))
    );
    Ok(())
}

#[test]
fn rejects_read_only_and_invalid_utf8_offsets_before_transform() -> Result<(), EditingError> {
    let snapshot = DocumentSnapshot::new("⭐️", ByteSelection::new(0, 0), 0, true)?;
    assert_eq!(
        MarkdownEditor::transform(&snapshot, Op::Bold),
        Err(EditingError::ReadOnly)
    );
    let snapshot = DocumentSnapshot::new("é", ByteSelection::new(1, 1), 0, false);
    assert!(matches!(
        snapshot,
        Err(EditingError::InvalidByteOffset { offset: 1, len: 2 })
    ));
    Ok(())
}
