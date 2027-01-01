use crate::{WorkspaceBulkClose, WorkspaceOwnerUnavailable};

pub(super) const INVALID_INDEX: usize = 91;
pub(super) const BASE: &[(usize, bool, bool)] =
    &[(2, true, true), (0, false, true), (1, false, false)];

#[derive(Clone, Copy)]
pub(super) enum Action {
    Normal(usize),
    Force(usize),
    Bulk(WorkspaceBulkClose),
    Pin(usize),
}

#[derive(Clone, Copy)]
pub(super) enum Outcome {
    Closed(Option<usize>),
    Pending,
    Pinned,
    PolicyMissing,
    Bulk,
    InvalidOthers,
    Pin(Option<bool>),
}

pub(super) struct Case {
    pub name: &'static str,
    pub action: Action,
    pub policy: Option<bool>,
    pub outcome: Outcome,
    pub unavailable: &'static [WorkspaceOwnerUnavailable],
    pub save: bool,
    pub slots: &'static [(usize, bool, bool)],
    pub raw: Option<usize>,
    pub active: Option<usize>,
    pub recent: &'static [(usize, bool)],
    pub deleted: &'static [usize],
    pub group_members: &'static [usize],
    pub pending_close: Option<usize>,
    pub epoch: u64,
}

pub(super) const fn baseline(action: Action) -> Case {
    Case {
        name: "",
        action,
        policy: Some(true),
        outcome: Outcome::Bulk,
        unavailable: &[],
        save: true,
        slots: BASE,
        raw: Some(1),
        active: Some(0),
        recent: &[],
        deleted: &[],
        group_members: &[0, 2],
        pending_close: Some(1),
        epoch: 0,
    }
}
