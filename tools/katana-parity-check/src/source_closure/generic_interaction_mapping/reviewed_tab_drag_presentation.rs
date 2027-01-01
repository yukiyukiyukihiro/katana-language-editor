use super::{PopupPresentation, SurfaceContract, validation::HOST_DRAG_INTERACTION};
use crate::source_closure::requirement_diagnostic::{
    REORDER_START, SAME_SLOT_TRANSFER_START, SAME_SLOT_UNGROUP_START,
};

const PATH: &[&str] = &["Tabs", "Document tab"];
const SURFACE: SurfaceContract = SurfaceContract {
    component: "EguiTextCommandSurface retained tab-strip drag and drop",
    transit: "The tab strip supplies an opaque drag checkpoint; the workspace host consumes one accepted drop, applies the move, and saves the session",
};
const REORDER: &[&str] = &[
    "An eligible document tab is dragged to a valid insertion boundary at a different position",
    "One drop reorders the document and saves its resulting workspace state",
];
const SAME_SLOT_TRANSFER: &[&str] = &[
    "A document tab is dragged to another group at the same document position",
    "One drop moves the membership and saves the workspace with document order preserved",
];
const SAME_SLOT_UNGROUP: &[&str] = &[
    "A grouped document tab is dragged to an ungrouped insertion boundary at the same position",
    "One drop removes group membership while preserving document order",
];

pub(super) fn presentation(action: &str, start_line: usize) -> Option<PopupPresentation> {
    let (label, state_preconditions) = match (action, start_line) {
        ("ReorderDocument", REORDER_START) => ("Drop at another position", REORDER),
        ("ReorderDocument", SAME_SLOT_TRANSFER_START) => (
            "Drop into another group at the same position",
            SAME_SLOT_TRANSFER,
        ),
        ("ReorderDocument", SAME_SLOT_UNGROUP_START) => (
            "Drop outside the group at the same position",
            SAME_SLOT_UNGROUP,
        ),
        _ => return None,
    };
    Some(PopupPresentation {
        interaction: HOST_DRAG_INTERACTION,
        path: PATH,
        label,
        state_preconditions,
        surface: &SURFACE,
    })
}
