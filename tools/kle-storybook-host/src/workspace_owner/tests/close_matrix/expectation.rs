use super::{C_SLOT, Case, D_SLOT, ExpectedRegistry};

pub(super) fn current_pending(case: &Case) -> Option<usize> {
    case.pending_close?;
    // 原本literal表の文書0が発行時対象であり、並び替え後のslot番号とは区別する。
    case.slots.iter().position(|slot| slot.0 == 0)
}

pub(super) fn registry(case: &Case) -> ExpectedRegistry {
    ExpectedRegistry {
        slots: case.slots,
        raw: case.raw,
        recent: case.recent,
        pending: &[C_SLOT, D_SLOT],
        deleted: case.deleted,
    }
}
