use super::types::SourceActionFact;

const FILENAME: &str = "crates/katana-ui/src/views/modals/search_tabs/filename_tab.rs";
const FILENAME_SHA: &str =
    "sha256:7567891b6c28feaa8db8cf82c6e1d70ac0d270f0ccae9342baf98b142f8cc503";
const FILENAME_CLICK: &str =
    "katana:crates/katana-ui/src/views/modals/search_tabs/filename_tab.rs:109:38-109:83";
const MARKDOWN: &str = "crates/katana-ui/src/views/modals/search_tabs/md_tab.rs";
const MARKDOWN_SHA: &str =
    "sha256:3c54db203c0c44bf65d228623859afcda56eb8dca4ee548ae81a1821f0362d27";
const MARKDOWN_CLICK: &str =
    "katana:crates/katana-ui/src/views/modals/search_tabs/md_tab.rs:111:42-115:33";

/* WHY: 結果を開く操作は、検索条件の更新や履歴操作とは別の経路にある。 */
pub(super) fn accepts_requirement(
    action: &str,
    fact: &SourceActionFact,
    requirement: &str,
) -> bool {
    match (
        action,
        fact.path.as_str(),
        fact.sha256.as_str(),
        fact.span.as_str(),
    ) {
        ("SelectDocument", FILENAME, FILENAME_SHA, FILENAME_CLICK) => {
            requirement == "workspace-search.filename-result-select"
        }
        ("SelectDocumentAndJump", MARKDOWN, MARKDOWN_SHA, MARKDOWN_CLICK) => {
            requirement == "workspace-search.markdown-result-jump"
        }
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filename_result_activation_does_not_change_query() {
        let filename = SourceActionFact {
            path: FILENAME.into(),
            sha256: FILENAME_SHA.into(),
            span: FILENAME_CLICK.into(),
        };
        assert!(accepts_requirement(
            "SelectDocument",
            &filename,
            "workspace-search.filename-result-select"
        ));
        assert!(!accepts_requirement(
            "SelectDocument",
            &filename,
            "workspace-search.filename-filter-family"
        ));
    }

    #[test]
    fn markdown_result_activation_does_not_change_history() {
        let markdown = SourceActionFact {
            path: MARKDOWN.into(),
            sha256: MARKDOWN_SHA.into(),
            span: MARKDOWN_CLICK.into(),
        };
        assert!(accepts_requirement(
            "SelectDocumentAndJump",
            &markdown,
            "workspace-search.markdown-result-jump"
        ));
        assert!(!accepts_requirement(
            "SelectDocumentAndJump",
            &markdown,
            "workspace-search.markdown-history-family"
        ));
    }
}
