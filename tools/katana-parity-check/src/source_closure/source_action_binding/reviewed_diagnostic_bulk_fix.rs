use super::types::SourceActionFact;

const PANEL: &str = "crates/katana-ui/src/views/panels/problems/ui.rs";
const PANEL_SHA: &str = "sha256:da28c11efb73b980bc6811084cfeef9795e37d1c0e7899d3cb8bc340fdca40c2";
const BULK_FIX_SPAN: &str = "katana:crates/katana-ui/src/views/panels/problems/ui.rs:102:44-104:45";

pub(super) fn accepts_requirement(
    action: &str,
    fact: &SourceActionFact,
    requirement: &str,
) -> bool {
    let is_bulk_fix = action == "ApplyLintFixesForFiles"
        && fact.path == PANEL
        && fact.sha256 == PANEL_SHA
        && fact.span == BULK_FIX_SPAN;
    /* WHY: この分岐は現在表示しているファイルの一括修正だけを要求する。 */
    !is_bulk_fix || requirement == "diagnostic.fix-all-visible"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bulk_fix_only_matches_the_fixed_visible_batch_requirement() {
        let action = "ApplyLintFixesForFiles";
        let mut fact = SourceActionFact {
            path: PANEL.into(),
            sha256: PANEL_SHA.into(),
            span: BULK_FIX_SPAN.into(),
        };
        assert!(accepts_requirement(
            action,
            &fact,
            "diagnostic.fix-all-visible"
        ));
        for requirement in [
            "diagnostic.collapse-all",
            "diagnostic.empty-state",
            "diagnostic.expand-all",
            "diagnostic.problems-panel-close",
            "diagnostic.problems-scope-open-tabs",
            "diagnostic.problems-scope-active-tab",
        ] {
            assert!(!accepts_requirement(action, &fact, requirement));
        }
        fact.sha256.push('0');
        assert!(accepts_requirement(
            action,
            &fact,
            "diagnostic.problems-scope-open-tabs"
        ));
    }
}
