use crate::{WorkspaceBulkClose, WorkspaceOwnerUnavailable};

use super::case_types::baseline;
pub(super) use super::case_types::{Action, BASE, Case, INVALID_INDEX, Outcome};
const B_ONLY: &[(usize, bool, bool)] = &[(2, true, true)];
const B_UNLOADED: &[(usize, bool, bool)] = &[(2, true, true), (1, false, false)];
const PREVIEWS: &[WorkspaceOwnerUnavailable] = &[WorkspaceOwnerUnavailable::ClosedTabPreviews];
const CLOSED: &[WorkspaceOwnerUnavailable] = &[
    WorkspaceOwnerUnavailable::ClosedTabPreviews,
    WorkspaceOwnerUnavailable::ClosedDocumentDiagnostics,
];

/* WHY: 固定原典の分岐をliteralで保持し、bulk/storeの再実行を期待値生成に使わない。 */
pub(super) const INVALID_PIN: Case = Case {
    name: "invalid pin still saves",
    outcome: Outcome::Pin(None),
    ..baseline(Action::Pin(INVALID_INDEX))
};

pub(super) const CASES: &[Case] = &[
    Case {
        name: "normal dirty confirm true",
        outcome: Outcome::Pending,
        save: false,
        unavailable: &[WorkspaceOwnerUnavailable::DirtyConfirmationUi],
        ..baseline(Action::Normal(1))
    },
    Case {
        name: "normal dirty confirm false preserves pending",
        policy: Some(false),
        outcome: Outcome::Closed(Some(0)),
        unavailable: CLOSED,
        slots: B_UNLOADED,
        raw: Some(0),
        active: Some(2),
        recent: &[(0, false)],
        deleted: &[0],
        group_members: &[2],
        epoch: 1,
        ..baseline(Action::Normal(1))
    },
    Case {
        name: "normal dirty missing policy",
        policy: None,
        save: false,
        outcome: Outcome::PolicyMissing,
        ..baseline(Action::Normal(1))
    },
    Case {
        name: "normal pinned preserves pending",
        outcome: Outcome::Pinned,
        save: false,
        ..baseline(Action::Normal(0))
    },
    Case {
        name: "normal unloaded nonactive",
        outcome: Outcome::Closed(Some(1)),
        unavailable: CLOSED,
        slots: &[(2, true, true), (0, false, true)],
        recent: &[(1, false)],
        deleted: &[1],
        ..baseline(Action::Normal(2))
    },
    Case {
        name: "normal invalid still saves keeps pending",
        outcome: Outcome::Closed(None),
        unavailable: PREVIEWS,
        ..baseline(Action::Normal(INVALID_INDEX))
    },
    Case {
        name: "explicit force dirty clears pending",
        outcome: Outcome::Closed(Some(0)),
        unavailable: CLOSED,
        slots: B_UNLOADED,
        raw: Some(0),
        active: Some(2),
        recent: &[(0, false)],
        deleted: &[0],
        group_members: &[2],
        pending_close: None,
        epoch: 1,
        ..baseline(Action::Force(1))
    },
    Case {
        name: "explicit force pinned bypass",
        outcome: Outcome::Closed(Some(2)),
        unavailable: CLOSED,
        slots: &[(0, false, true), (1, false, false)],
        raw: Some(1),
        active: Some(1),
        recent: &[(2, true)],
        deleted: &[2],
        group_members: &[0],
        pending_close: None,
        epoch: 1,
        ..baseline(Action::Force(0))
    },
    Case {
        name: "explicit force invalid clears pending",
        outcome: Outcome::Closed(None),
        unavailable: PREVIEWS,
        pending_close: None,
        ..baseline(Action::Force(INVALID_INDEX))
    },
    Case {
        name: "others valid selects unloaded and retains pinned",
        slots: B_UNLOADED,
        raw: Some(1),
        active: Some(1),
        recent: &[(0, false)],
        deleted: &[0],
        group_members: &[2],
        epoch: 1,
        ..baseline(Action::Bulk(WorkspaceBulkClose::Others(2)))
    },
    Case {
        name: "others invalid no save",
        outcome: Outcome::InvalidOthers,
        save: false,
        ..baseline(Action::Bulk(WorkspaceBulkClose::Others(INVALID_INDEX)))
    },
    Case {
        name: "right valid dirty bypass",
        slots: B_ONLY,
        raw: Some(0),
        active: Some(2),
        recent: &[(0, false), (1, false)],
        deleted: &[0, 1],
        group_members: &[2],
        unavailable: PREVIEWS,
        epoch: 1,
        ..baseline(Action::Bulk(WorkspaceBulkClose::Right(0)))
    },
    Case {
        name: "right invalid saves no removal",
        unavailable: PREVIEWS,
        ..baseline(Action::Bulk(WorkspaceBulkClose::Right(INVALID_INDEX)))
    },
    Case {
        name: "left valid dirty bypass",
        slots: B_UNLOADED,
        raw: Some(0),
        active: Some(2),
        recent: &[(0, false)],
        deleted: &[0],
        group_members: &[2],
        unavailable: PREVIEWS,
        epoch: 1,
        ..baseline(Action::Bulk(WorkspaceBulkClose::Left(2)))
    },
    Case {
        name: "left invalid keeps pinned",
        slots: B_ONLY,
        raw: Some(0),
        active: Some(2),
        recent: &[(0, false), (1, false)],
        deleted: &[0, 1],
        group_members: &[2],
        unavailable: PREVIEWS,
        epoch: 1,
        ..baseline(Action::Bulk(WorkspaceBulkClose::Left(INVALID_INDEX)))
    },
    Case {
        name: "all dirty bypass retains pinned",
        slots: B_ONLY,
        raw: Some(0),
        active: Some(2),
        recent: &[(0, false), (1, false)],
        deleted: &[0, 1],
        group_members: &[2],
        unavailable: PREVIEWS,
        epoch: 1,
        ..baseline(Action::Bulk(WorkspaceBulkClose::All))
    },
    Case {
        name: "pin active removes member but keeps group",
        outcome: Outcome::Pin(Some(true)),
        slots: &[(2, true, true), (0, true, true), (1, false, false)],
        group_members: &[2],
        ..baseline(Action::Pin(1))
    },
    Case {
        name: "unpin retains existing group membership",
        outcome: Outcome::Pin(Some(false)),
        slots: &[(2, false, true), (0, false, true), (1, false, false)],
        ..baseline(Action::Pin(0))
    },
    INVALID_PIN,
];
