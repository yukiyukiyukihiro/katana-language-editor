use super::types::SourceActionFact;

const CONTROLS: &str = "crates/katana-ui/src/views/panels/preview/side_panel_tools_inner.rs";
const CONTROLS_SHA: &str =
    "sha256:9d9dfca9e620dcfd42d3115a59a58482317f39bf2b6a857f3cf736e391b9539c";
const PREFIX: &str = "katana:crates/katana-ui/src/views/panels/preview/side_panel_tools_inner.rs:";

const ROUTES: &[(&str, &str, &[&str])] = &[
    ("SetViewMode", "34:50-34:89", &["view.set-mode.split"]),
    (
        "SetViewMode",
        "36:50-36:95",
        &["view.set-mode.preview-only"],
    ),
    (
        "ToggleScrollSync",
        "62:50-62:83",
        &["view.scroll-sync.enable", "view.scroll-sync.disable"],
    ),
    (
        "SetSplitDirection",
        "106:58-106:96",
        &[
            "view.split-direction.horizontal-to-vertical",
            "view.split-direction.vertical-to-horizontal",
        ],
    ),
    (
        "SetPaneOrder",
        "129:58-129:92",
        &[
            "view.pane-order.editor-to-preview-first",
            "view.pane-order.preview-to-editor-first",
        ],
    ),
];

pub(super) fn accepts_requirement(
    action: &str,
    fact: &SourceActionFact,
    requirement: &str,
) -> bool {
    if fact.path != CONTROLS || fact.sha256 != CONTROLS_SHA {
        return true;
    }
    let Some(span) = fact.span.strip_prefix(PREFIX) else {
        return true;
    };
    ROUTES
        .iter()
        .find(|(variant, site, _)| action == *variant && span == *site)
        .is_none_or(|(_, _, requirements)| requirements.contains(&requirement))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinned_tool_controls_match_their_own_transitions() {
        for &(action, span, requirements) in ROUTES {
            let fact = SourceActionFact {
                path: CONTROLS.into(),
                sha256: CONTROLS_SHA.into(),
                span: format!("{PREFIX}{span}"),
            };
            assert!(!accepts_requirement(
                action,
                &fact,
                "preview.side-rail.tools-panel"
            ));
            for &requirement in ROUTES.iter().flat_map(|(_, _, requirements)| *requirements) {
                assert_eq!(
                    accepts_requirement(action, &fact, requirement),
                    requirements.contains(&requirement),
                );
            }
        }
    }
}
