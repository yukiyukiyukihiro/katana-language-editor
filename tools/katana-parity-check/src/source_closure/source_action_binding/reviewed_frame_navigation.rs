use super::types::SourceActionFact;

const FRAME: &str = "crates/katana-ui/src/views/app_frame/ui.rs";
const FRAME_SHA: &str = "sha256:1be493e979d2910485bcbd27aedec6949f451500a1be8b81100555adfe9a8be1";
const LANGUAGE: &str = "katana:crates/katana-ui/src/views/app_frame/ui.rs:106:40-106:87";
const VIRTUAL: &str = "katana:crates/katana-ui/src/views/app_frame/ui.rs:113:20-113:76";
const RELATIVE: &str = "katana:crates/katana-ui/src/views/app_frame/ui.rs:127:36-127:67";
const TABS: &str = "document.tab-operation-family";
const STATUS: &str = "status.message-severity";

/* WHY: フレーム内のリンク処理とステータス表示は別経路。言語切替は既存タブの本文を差し替える。 */
pub(super) fn accepts_requirement(
    action: &str,
    fact: &SourceActionFact,
    requirement: &str,
) -> bool {
    if fact.path != FRAME || fact.sha256 != FRAME_SHA {
        return true;
    }
    match (action, fact.span.as_str()) {
        ("SelectDocument", VIRTUAL | RELATIVE) => requirement == TABS,
        ("SwitchDemoLanguage", LANGUAGE) => ![STATUS, TABS].contains(&requirement),
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn link_opening_can_select_a_document_without_becoming_status_presentation() {
        for span in [VIRTUAL, RELATIVE] {
            let fact = SourceActionFact {
                path: FRAME.into(),
                sha256: FRAME_SHA.into(),
                span: span.into(),
            };
            assert!(accepts_requirement("SelectDocument", &fact, TABS));
            assert!(!accepts_requirement("SelectDocument", &fact, STATUS));
        }
    }

    #[test]
    fn demo_language_does_not_select_a_tab_or_render_a_status_message() {
        let fact = SourceActionFact {
            path: FRAME.into(),
            sha256: FRAME_SHA.into(),
            span: LANGUAGE.into(),
        };
        for requirement in [STATUS, TABS] {
            assert!(!accepts_requirement(
                "SwitchDemoLanguage",
                &fact,
                requirement
            ));
        }
    }
}
