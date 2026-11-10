use super::settings;
use katana_language_editor::editing::{ByteSelection, DocumentSnapshot};
use katana_language_editor::markdown::MarkdownEditor;

const INPUT: &str = include_str!(
    "../../../crates/katana-language-editor/src/markdown/fixtures/frontmatter-adjacent.input.md"
);
const EXPECTED: &str = include_str!(
    "../../../crates/katana-language-editor/src/markdown/fixtures/frontmatter-adjacent.expected.md"
);

#[test]
fn bundled_options_format_shared_frontmatter_fixture() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let resolved = settings(dir.path()).resolve()?;
    let snapshot = DocumentSnapshot::new(INPUT, ByteSelection::new(0, 0), 1, false)?;
    let outcome = MarkdownEditor::format(&snapshot, resolved.enabled, &resolved.options)?;

    assert_eq!(outcome.content(), EXPECTED);
    assert_eq!(outcome.fix_count(), 1);
    Ok(())
}
