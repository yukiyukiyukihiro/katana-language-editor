use super::*;

pub(super) fn pinned_tool_controls_match_their_own_transitions() {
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
                requirements.contains(&requirement)
            );
        }
    }
}

pub(super) fn pinned_code_preview_switch_preserves_both_possible_modes() {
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

pub(super) fn pinned_side_rail_buttons_preserve_their_independent_requirements() {
    for &(action, span, own) in SIDE_RAIL_ROUTES {
        let fact = SourceActionFact {
            path: SIDE_RAIL.into(),
            sha256: SIDE_RAIL_SHA.into(),
            span: format!("katana:{SIDE_RAIL}:{span}"),
        };
        for &requirement in SIDE_RAIL_ROUTES
            .iter()
            .flat_map(|(_, _, requirements)| *requirements)
        {
            assert_eq!(
                accepts_requirement(action, &fact, requirement),
                own.contains(&requirement)
            );
        }
    }
}

pub(super) fn pinned_export_item_carries_each_format_but_does_not_open_the_panel() {
    let (action, span, formats) = EXPORT_PANEL_ROUTES[0];
    let fact = SourceActionFact {
        path: EXPORT_PANEL.into(),
        sha256: EXPORT_PANEL_SHA.into(),
        span: format!("katana:{EXPORT_PANEL}:{span}"),
    };
    for format in formats {
        assert!(accepts_requirement(action, &fact, format));
    }
    assert!(!accepts_requirement(
        action,
        &fact,
        "preview.side-rail.export-panel"
    ));
}
