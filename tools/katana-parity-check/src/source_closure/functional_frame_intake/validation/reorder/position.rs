use super::{Forwarding, Host};

pub(super) fn validate_hosts(
    input: &Forwarding,
    applied: &Forwarding,
    settled: &Forwarding,
    (before_index, after_index): (usize, usize),
) -> bool {
    input.host.before == input.host.after
        && input.host.before == applied.host.before
        && applied.host.after == settled.host.before
        && applied.host.after == settled.host.after
        && same_host_except_index(&input.host.before, &applied.host.after)
        && active_index(&input.host.before) == Some(before_index)
        && active_index(&applied.host.after) == Some(after_index)
        && before_index != after_index
}

fn active_index(host: &Host) -> Option<usize> {
    match host {
        Host::Text { active_index, .. } => Some(*active_index),
        _ => None,
    }
}

fn same_host_except_index(left: &Host, right: &Host) -> bool {
    let mut left = left.clone();
    let Host::Text { active_index, .. } = right else {
        return false;
    };
    let Host::Text {
        active_index: left_index,
        ..
    } = &mut left
    else {
        return false;
    };
    *left_index = *active_index;
    &left == right
}
