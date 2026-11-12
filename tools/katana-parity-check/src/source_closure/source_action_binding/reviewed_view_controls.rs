use super::types::SourceActionFact;

const CONTROLS: &str = "crates/katana-ui/src/views/panels/preview/side_panel_tools_inner.rs";
const CONTROLS_SHA: &str =
    "sha256:9d9dfca9e620dcfd42d3115a59a58482317f39bf2b6a857f3cf736e391b9539c";
const CODE_PREVIEW: &str = "crates/katana-ui/src/views/panels/preview/tangochou.rs";
const CODE_PREVIEW_SHA: &str =
    "sha256:52183b7ffdc398fbd5c4c69f6e11ade0c5bea03705a9cb15993f4c07d42b3aba";

type Route = (&'static str, &'static str, &'static [&'static str]);

const TOOL_ROUTES: &[Route] = &[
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

const CODE_PREVIEW_ROUTES: &[Route] = &[(
    "SetViewMode",
    "175:24-175:75",
    &["view.set-mode.code-only", "view.set-mode.preview-only"],
)];

pub(super) fn accepts_requirement(
    action: &str,
    fact: &SourceActionFact,
    requirement: &str,
) -> bool {
    let routes = match (fact.path.as_str(), fact.sha256.as_str()) {
        (CONTROLS, CONTROLS_SHA) => TOOL_ROUTES,
        (CODE_PREVIEW, CODE_PREVIEW_SHA) => CODE_PREVIEW_ROUTES,
        _ => return true,
    };
    let Some((path, span)) = fact
        .span
        .strip_prefix("katana:")
        .and_then(|site| site.split_once(':'))
    else {
        return true;
    };
    path != fact.path
        || routes
            .iter()
            .find(|(variant, site, _)| action == *variant && span == *site)
            .is_none_or(|(_, _, requirements)| requirements.contains(&requirement))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinned_tool_controls_match_their_own_transitions() {
        for &(action, span, requirements) in TOOL_ROUTES {
            let fact = SourceActionFact {
                path: CONTROLS.into(),
                sha256: CONTROLS_SHA.into(),
                span: format!("katana:{CONTROLS}:{span}"),
            };
            assert!(!accepts_requirement(
                action,
                &fact,
                "preview.side-rail.tools-panel"
            ));
            for &requirement in TOOL_ROUTES
                .iter()
                .flat_map(|(_, _, requirements)| *requirements)
            {
                assert_eq!(
                    accepts_requirement(action, &fact, requirement),
                    requirements.contains(&requirement),
                );
            }
        }
    }

    #[test]
    fn pinned_code_preview_switch_preserves_both_possible_modes() {
        let (action, span, modes) = CODE_PREVIEW_ROUTES[0];
        let mut fact = SourceActionFact {
            path: CODE_PREVIEW.into(),
            sha256: CODE_PREVIEW_SHA.into(),
            span: format!("katana:{CODE_PREVIEW}:{span}"),
        };
        for mode in modes {
            assert!(accepts_requirement(action, &fact, mode));
        }
        assert!(!accepts_requirement(action, &fact, "view.set-mode.split"));
        fact.sha256.clear();
        assert!(accepts_requirement(action, &fact, "view.set-mode.split"));
    }
}
