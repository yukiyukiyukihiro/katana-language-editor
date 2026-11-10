use super::super::{
    expected::ExpectedRegistry,
    fixture::{C_SLOT, D_SLOT},
};

pub(super) const GROUP_ADD: ExpectedRegistry = ExpectedRegistry {
    slots: &[
        (0, false, true),
        (1, false, false),
        (2, false, true),
        (C_SLOT, false, true),
    ],
    raw: Some(C_SLOT),
    recent: &[],
    pending: &[D_SLOT],
    deleted: &[],
};
pub(super) const GROUP_POLL: ExpectedRegistry = ExpectedRegistry {
    slots: &[
        (0, false, true),
        (1, false, false),
        (2, false, true),
        (C_SLOT, false, true),
        (D_SLOT, false, false),
    ],
    raw: Some(C_SLOT),
    recent: &[],
    pending: &[],
    deleted: &[],
};
pub(super) const GROUP_FOREGROUND: ExpectedRegistry = ExpectedRegistry {
    slots: &[
        (0, false, true),
        (1, false, false),
        (2, false, true),
        (C_SLOT, false, true),
        (D_SLOT, false, true),
    ],
    raw: Some(D_SLOT),
    recent: &[],
    pending: &[],
    deleted: &[],
};
