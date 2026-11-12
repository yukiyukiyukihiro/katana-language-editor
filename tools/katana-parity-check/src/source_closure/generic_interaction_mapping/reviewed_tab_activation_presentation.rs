use super::{PopupPresentation, tab_group::GROUP_SURFACE, tab_menu::SURFACE};
use crate::source_closure::{
    requirement_binding::RequirementBinding,
    requirement_diagnostic::{NAV, NEXT_NAV_START, PREVIOUS_NAV_START},
};

const TABS: &[&str] = &["Tabs"];
const GROUP: &[&str] = &["Tabs", "Tab group"];
const NAVIGATION: &[&str] = &["Tabs", "Tab navigation"];

pub(super) fn presentation(
    action: &str,
    binding: &RequirementBinding,
) -> Option<PopupPresentation> {
    match action {
        "ToggleCollapseTabGroup" => Some(PopupPresentation {
            interaction: "toolbar_activation",
            path: GROUP,
            label: "Group header",
            surface: &GROUP_SURFACE,
            state_preconditions: &[
                "An expanded or collapsed group has a visible header",
                "The click toggles the group; active-member fallback is checked per branch",
            ],
        }),
        "SelectDocument" if binding.source_path == NAV => navigation(binding.span_start_line),
        "SelectDocument" => Some(PopupPresentation {
            interaction: "selection",
            path: TABS,
            label: "Inactive document tab",
            surface: &SURFACE,
            state_preconditions: &[
                "A mounted inactive document tab is visible",
                "Selecting the tab activates its document",
            ],
        }),
        _ => None,
    }
}

fn navigation(start_line: usize) -> Option<PopupPresentation> {
    let label = match start_line {
        PREVIOUS_NAV_START => "Previous tab",
        NEXT_NAV_START => "Next tab",
        _ => return None,
    };
    Some(PopupPresentation {
        interaction: "toolbar_activation",
        path: NAVIGATION,
        label,
        surface: &SURFACE,
        state_preconditions: &[
            "More than one document is open and the active document is known",
            "Selection wraps in raw document order",
        ],
    })
}
