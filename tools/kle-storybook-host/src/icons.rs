use katana_language_editor::markdown::MarkdownOperation;
use katana_ui_core::molecule::command_chrome::CommandChromeIcon;

pub(crate) struct CommandIcons;

impl CommandIcons {
    pub(crate) fn for_operation(operation: MarkdownOperation) -> CommandChromeIcon {
        match operation {
            MarkdownOperation::Bold => CommandChromeIcon::EmphasisStrong,
            MarkdownOperation::Italic => CommandChromeIcon::EmphasisItalic,
            MarkdownOperation::Strikethrough => CommandChromeIcon::Strike,
            MarkdownOperation::InlineCode => CommandChromeIcon::InlineCode,
            MarkdownOperation::Heading1 => CommandChromeIcon::HeadingOne,
            MarkdownOperation::Heading2 => CommandChromeIcon::HeadingTwo,
            MarkdownOperation::Heading3 => CommandChromeIcon::HeadingThree,
            MarkdownOperation::BulletList => CommandChromeIcon::ListUnordered,
            MarkdownOperation::NumberedList => CommandChromeIcon::ListOrdered,
            MarkdownOperation::Blockquote => CommandChromeIcon::Quote,
            MarkdownOperation::CodeBlock(_) => CommandChromeIcon::CodeBlock,
            MarkdownOperation::HorizontalRule => CommandChromeIcon::Rule,
            MarkdownOperation::InsertLink => CommandChromeIcon::Link,
            MarkdownOperation::InsertTable => CommandChromeIcon::Table,
        }
    }
}
