use super::observations::assert_exact;
use super::support::{Op, run, state};

#[test]
fn history_capacity_matches_reference_after_more_than_one_hundred_points() {
    let states: Vec<_> = (0..103)
        .map(|n| {
            let text = n.to_string();
            state(&text, text.chars().count(), 0, Some(n as f32), n % 2 == 0)
        })
        .collect();
    let mut operations = Vec::new();
    for index in 0..states.len() {
        operations.push(Op::Checkpoint(index));
    }
    for _ in 0..states.len() {
        operations.push(Op::UndoCurrent);
    }
    for _ in 0..states.len() {
        operations.push(Op::RedoCurrent);
    }
    let restored = run("capacity-103", &states, &operations);
    assert_exact(
        Some(&restored),
        states.last(),
        "capacity-103: full roundtrip",
    );
}
