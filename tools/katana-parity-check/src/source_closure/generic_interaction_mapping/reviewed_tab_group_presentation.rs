use super::{PopupPresentation, SurfaceContract};

pub(super) const GROUP_SURFACE: SurfaceContract = SurfaceContract {
    component: "EguiTextCommandSurface tab-strip group menu",
    transit: "The tab-strip lease forwards an opaque group proposal to the workspace host; its next update applies and saves the group change",
};

const GROUP_MENU: &[&str] = &["Tabs", "Tab group", "Group menu"];

const GROUP_PRESENTATIONS: &[(&str, PopupPresentation)] = &[
    (
        "RenameTabGroup",
        PopupPresentation {
            interaction: "text_input",
            path: GROUP_MENU,
            surface: &GROUP_SURFACE,
            label: "Group name",
            state_preconditions: &[
                "Open tab-group menu",
                "Rename is offered and the group name changes",
            ],
        },
    ),
    (
        "RecolorTabGroup",
        PopupPresentation {
            interaction: "context_menu",
            path: GROUP_MENU,
            surface: &GROUP_SURFACE,
            label: "Color swatch",
            state_preconditions: &[
                "Open tab-group menu",
                "The offered swatch changes the group color",
            ],
        },
    ),
    (
        "CloseTabGroup",
        PopupPresentation {
            interaction: "context_menu",
            path: GROUP_MENU,
            surface: &GROUP_SURFACE,
            label: "Close Group",
            state_preconditions: &[
                "Open tab-group menu with an open group member",
                "Close removes the group and its open members, and records them for restore",
            ],
        },
    ),
    (
        "UngroupTabGroup",
        PopupPresentation {
            interaction: "context_menu",
            path: GROUP_MENU,
            surface: &GROUP_SURFACE,
            label: "Ungroup",
            state_preconditions: &[
                "Open tab-group menu for an existing group",
                "Remove the group while keeping its documents open and persist the workspace",
            ],
        },
    ),
];

pub(super) fn presentation(action: &str) -> Option<PopupPresentation> {
    GROUP_PRESENTATIONS
        .iter()
        .find_map(|(name, view)| (*name == action).then_some(*view))
}
