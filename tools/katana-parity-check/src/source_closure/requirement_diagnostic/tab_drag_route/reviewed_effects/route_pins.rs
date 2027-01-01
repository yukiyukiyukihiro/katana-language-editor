use super::{
    DECISION, DISPATCH, REORDER_START, REQUIREMENT, RoutePin, SAME_SLOT_TRANSFER_START,
    SAME_SLOT_UNGROUP_START,
};

pub(super) struct ReviewedDragRoute {
    pub(super) id: &'static str,
    pub(super) route: RoutePin,
    pub(super) excerpt_sha: &'static str,
    pub(super) construction: &'static str,
}

pub(super) const ROUTES: &[ReviewedDragRoute] = &[
    ReviewedDragRoute {
        id: "reorder",
        route: RoutePin {
            requirement: REQUIREMENT,
            action: "ReorderDocument",
            binding_path: DECISION,
            branch_lines: (REORDER_START, 65),
            construction_lines: (61, 65),
            dispatch_path: DISPATCH,
            dispatch_lines: (35, 39),
        },
        excerpt_sha: "sha256:e2d783e01e2e2dca021f589fe636855b3688fd2b245ab2787068996c39d13b89",
        construction: "61:24-65:13",
    },
    ReviewedDragRoute {
        id: "same-slot-transfer",
        route: RoutePin {
            requirement: REQUIREMENT,
            action: "ReorderDocument",
            binding_path: DECISION,
            branch_lines: (SAME_SLOT_TRANSFER_START, 86),
            construction_lines: (81, 85),
            dispatch_path: DISPATCH,
            dispatch_lines: (35, 39),
        },
        excerpt_sha: "sha256:e5f9a2bf907abf208a541fd9d89e2399f219e4bad4cf04ea8087aa6961361eeb",
        construction: "81:25-85:21",
    },
    ReviewedDragRoute {
        id: "same-slot-ungroup",
        route: RoutePin {
            requirement: REQUIREMENT,
            action: "ReorderDocument",
            binding_path: DECISION,
            branch_lines: (SAME_SLOT_UNGROUP_START, 101),
            construction_lines: (96, 100),
            dispatch_path: DISPATCH,
            dispatch_lines: (35, 39),
        },
        excerpt_sha: "sha256:e5f9a2bf907abf208a541fd9d89e2399f219e4bad4cf04ea8087aa6961361eeb",
        construction: "96:25-100:21",
    },
];
