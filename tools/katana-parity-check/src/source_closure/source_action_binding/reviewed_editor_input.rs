use super::types::SourceActionFact;

const EDITOR: &str = "crates/katana-ui/src/views/panels/editor/text_edit.rs";
const EDITOR_SHA: &str = "sha256:e7de8b50b6026e9bd1b02018c95c7b2d5a42be0319f00c3b5d19b294e0b2bf71";
const INTERCEPTED: &str =
    "katana:crates/katana-ui/src/views/panels/editor/text_edit.rs:177:26-177:57";
const IMAGE_URL: &str =
    "katana:crates/katana-ui/src/views/panels/editor/text_edit.rs:182:26-182:57";
const TEXT_CHANGED: &str =
    "katana:crates/katana-ui/src/views/panels/editor/text_edit.rs:184:26-184:65";

const RAW: &str = "paste.raw-image-selection-preservation";
const URL: &str = "paste.file-url-selection-preservation";
const TEXT: &[&str] = &[
    "text.editable",
    "text.ime-commit",
    "clipboard.text-cut-selection",
    "clipboard.text-paste",
];

/* WHY: 先に画像を処理し、両方の画像分岐を通過した本文変更だけが UpdateBuffer に届く。 */
pub(super) fn accepts_requirement(
    action: &str,
    fact: &SourceActionFact,
    requirement: &str,
) -> bool {
    if fact.path != EDITOR || fact.sha256 != EDITOR_SHA {
        return true;
    }
    match (action, fact.span.as_str()) {
        ("IngestClipboardImage", INTERCEPTED) => [RAW, URL].contains(&requirement),
        ("IngestClipboardImage", IMAGE_URL) => requirement == URL,
        ("UpdateBuffer", TEXT_CHANGED) => TEXT.contains(&requirement),
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn editor_fact(span: &str) -> SourceActionFact {
        SourceActionFact {
            path: EDITOR.into(),
            sha256: EDITOR_SHA.into(),
            span: span.into(),
        }
    }

    #[test]
    fn pre_edit_interception_can_handle_a_raw_image_or_an_image_url() {
        let intercepted = editor_fact(INTERCEPTED);
        assert!(accepts_requirement(
            "IngestClipboardImage",
            &intercepted,
            RAW
        ));
        assert!(accepts_requirement(
            "IngestClipboardImage",
            &intercepted,
            URL
        ));
        assert!(!accepts_requirement(
            "IngestClipboardImage",
            &intercepted,
            "clipboard.text-paste"
        ));
    }

    #[test]
    fn post_edit_image_request_uses_a_file_url_event() {
        let post_edit = editor_fact(IMAGE_URL);
        assert!(accepts_requirement("IngestClipboardImage", &post_edit, URL));
        assert!(!accepts_requirement(
            "IngestClipboardImage",
            &post_edit,
            RAW
        ));
    }

    #[test]
    fn buffer_update_needs_a_mutating_text_path() {
        let changed = editor_fact(TEXT_CHANGED);
        for requirement in TEXT {
            assert!(accepts_requirement("UpdateBuffer", &changed, requirement));
        }
        for requirement in [
            RAW,
            URL,
            "clipboard.text-copy-selection",
            "clipboard.text-cut-readonly",
        ] {
            assert!(!accepts_requirement("UpdateBuffer", &changed, requirement));
        }
    }
}
