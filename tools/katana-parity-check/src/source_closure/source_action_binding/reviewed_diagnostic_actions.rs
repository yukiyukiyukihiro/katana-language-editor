use super::types::SourceActionFact;

const PANEL: &str = "crates/katana-ui/src/views/panels/problems/ui.rs";
const PANEL_SHA: &str = "sha256:da28c11efb73b980bc6811084cfeef9795e37d1c0e7899d3cb8bc340fdca40c2";
const BULK_FIX_SPAN: &str = "katana:crates/katana-ui/src/views/panels/problems/ui.rs:102:44-104:45";

const RENDERER: &str = "crates/katana-ui/src/views/panels/problems/diagnostics_renderer.rs";
const RENDERER_SHA: &str =
    "sha256:d8dea7e8a969a49e1a2704504187f62212d7fde3d414861df3ef75bade9a41e3";
const RENDERER_PREFIX: &str =
    "katana:crates/katana-ui/src/views/panels/problems/diagnostics_renderer.rs:";

const RENDERER_ACTIONS: &[(&str, &str, &str)] = &[
    (
        "ApplyLintFixesForFiles",
        "43:34-45:22",
        "diagnostic.fix-file",
    ),
    (
        "SelectDocumentAndJump",
        "137:30-141:17",
        "diagnostic.row-select-jump",
    ),
    ("OpenLinterDoc", "156:38-159:25", "diagnostic.docs-request"),
    (
        "ApplyLintFixesForFiles",
        "176:38-182:26",
        "diagnostic.fix-entry",
    ),
];

pub(super) fn accepts_requirement(
    action: &str,
    fact: &SourceActionFact,
    requirement: &str,
) -> bool {
    pinned_requirement(action, fact).is_none_or(|expected| requirement == expected)
}

fn pinned_requirement(action: &str, fact: &SourceActionFact) -> Option<&'static str> {
    if action == "ApplyLintFixesForFiles"
        && fact.path == PANEL
        && fact.sha256 == PANEL_SHA
        && fact.span == BULK_FIX_SPAN
    {
        return Some("diagnostic.fix-all-visible");
    }
    if fact.path != RENDERER || fact.sha256 != RENDERER_SHA {
        return None;
    }
    /* WHY: 同じファイルの各操作は固有の入力と作用を持つ。 */
    let span = fact.span.strip_prefix(RENDERER_PREFIX)?;
    RENDERER_ACTIONS
        .iter()
        .find(|(variant, site, _)| action == *variant && span == *site)
        .map(|(_, _, requirement)| *requirement)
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
    #[test]
    fn diagnostics_renderer_routes_keep_their_own_requirements() {
        for &(action, span, requirement) in RENDERER_ACTIONS {
            let fact = SourceActionFact {
                path: RENDERER.into(),
                sha256: RENDERER_SHA.into(),
                span: format!("{RENDERER_PREFIX}{span}"),
            };
            assert!(accepts_requirement(action, &fact, requirement));
            for &(_, _, other) in RENDERER_ACTIONS {
                if other != requirement {
                    assert!(!accepts_requirement(action, &fact, other));
                }
            }
            assert!(!accepts_requirement(
                action,
                &fact,
                "diagnostic.file-collapse"
            ));
        }
    }
}
