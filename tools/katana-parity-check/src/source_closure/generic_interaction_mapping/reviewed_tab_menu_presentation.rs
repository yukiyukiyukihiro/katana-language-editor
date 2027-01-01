use super::{PopupPresentation, SurfaceContract};
use crate::source_closure::requirement_diagnostic::{
    RESTORE_OFFER_LINES, TRAILING_CLOSE, TRAILING_UNPIN,
};

const TAB: &[&str] = &["Tabs", "Document tab"];
const MENU: &[&str] = &["Tabs", "Document tab", "Tab menu"];

pub(super) const SURFACE: SurfaceContract = SurfaceContract {
    component: "EguiTextCommandSurface retained tab strip",
    transit: "The tab-strip lease forwards the opaque proposal to the workspace host; its next update evaluates the operation and persists applicable changes",
};

const RESTORE_OFFER_SURFACE: SurfaceContract = SurfaceContract {
    component: "EguiTextCommandSurface retained tab strip",
    transit: "The workspace projection offers Restore for a non-virtual tab while closed history exists; the retained KUC tab menu presents the offer",
};

pub(super) fn restore_offer(
    action: &str,
    branch_lines: (usize, usize),
) -> Option<PopupPresentation> {
    (action == "RestoreClosedDocument" && branch_lines == RESTORE_OFFER_LINES).then_some(
        PopupPresentation {
            interaction: "context_menu",
            path: MENU,
            surface: &RESTORE_OFFER_SURFACE,
            label: "Restore Closed Tab",
            state_preconditions: &[
                "The workspace has a nonempty closed-document history",
                "Open the context menu for a non-virtual document tab",
            ],
        },
    )
}

struct Operation {
    action: &'static str,
    label: &'static str,
    state_preconditions: &'static [&'static str],
}

const OPERATIONS: &[Operation] = &[
    Operation {
        action: "CloseDocument",
        label: "Close",
        state_preconditions: &[
            "Tab menu is open for an unpinned document",
            "Dirty confirmation is handled separately from the direct close",
        ],
    },
    Operation {
        action: "CloseOtherDocuments",
        label: "Close Others",
        state_preconditions: &[
            "Tab menu is open for an anchor document",
            "Close unpinned other documents and retain the anchor and pinned documents",
        ],
    },
    Operation {
        action: "CloseAllDocuments",
        label: "Close All",
        state_preconditions: &["Tab menu is open", "Close all unpinned documents"],
    },
    Operation {
        action: "CloseDocumentsToRight",
        label: "Close Tabs to Right",
        state_preconditions: &[
            "Tab menu is open for an anchor document",
            "Close unpinned documents strictly to the right of the anchor",
        ],
    },
    Operation {
        action: "CloseDocumentsToLeft",
        label: "Close Tabs to Left",
        state_preconditions: &[
            "Tab menu is open for an anchor document",
            "Close unpinned documents strictly to the left of the anchor",
        ],
    },
    Operation {
        action: "TogglePinDocument",
        label: "Pin",
        state_preconditions: &[
            "Tab menu is open for an unpinned non-virtual document",
            "The visible Pin command pins the document",
        ],
    },
    Operation {
        action: "RemoveTabFromGroup",
        label: "Remove from Group",
        state_preconditions: &[
            "Tab menu is open for an unpinned document that belongs to a group",
            "Removal keeps the document open and saves the changed group membership",
        ],
    },
    Operation {
        action: "RestoreClosedDocument",
        label: "Restore Closed Tab",
        state_preconditions: &[
            "Tab menu is open on a non-virtual document with a nonempty closed history",
            "Select the offered restore command to reopen the most recently closed document",
        ],
    },
];

pub(super) fn presentation(action: &str, path: &str) -> Option<PopupPresentation> {
    if let Some(trailing) = trailing_presentation(action, path) {
        return Some(trailing);
    }
    let operation = OPERATIONS.iter().find(|item| item.action == action)?;
    Some(PopupPresentation {
        interaction: "context_menu",
        path: MENU,
        surface: &SURFACE,
        label: operation.label,
        state_preconditions: operation.state_preconditions,
    })
}

fn trailing_presentation(action: &str, path: &str) -> Option<PopupPresentation> {
    let (label, state_preconditions) = match (action, path) {
        ("CloseDocument", TRAILING_CLOSE) => ("Close tab", CLOSE_PRECONDITIONS),
        ("TogglePinDocument", TRAILING_UNPIN) => ("Unpin", UNPIN_PRECONDITIONS),
        _ => return None,
    };
    Some(PopupPresentation {
        interaction: "toolbar_activation",
        path: TAB,
        surface: &SURFACE,
        label,
        state_preconditions,
    })
}

const CLOSE_PRECONDITIONS: &[&str] = &[
    "An unpinned document tab exposes its trailing close control",
    "Dirty confirmation is handled separately from the direct close",
];
const UNPIN_PRECONDITIONS: &[&str] = &[
    "A pinned tab exposes its trailing unpin control",
    "Selecting Unpin clears the pin and preserves the open document",
];
