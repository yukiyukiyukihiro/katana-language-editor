use super::support::{Op, run, state};

fn decode_operation(choice: usize, time: f64, state_index: usize) -> Op {
    match choice {
        0 => Op::Feed(time, state_index),
        1 => Op::Checkpoint(state_index),
        2 => Op::Undo(state_index),
        3 => Op::Redo(state_index),
        4 => Op::UndoCurrent,
        _ => Op::RedoCurrent,
    }
}

#[test]
fn deterministic_bounded_action_timestamp_sweep_matches_reference() {
    let states = vec![
        state("", 0, 0, None, false),
        state("a", 1, 0, None, false),
        state("ab", 2, 0, Some(3.0), true),
    ];
    let times = [0.0, 0.0, 0.999_999_94, 1.0, 30.0, 30.999_998, 31.0];
    for start in 0..4 {
        for encoded in 0..1296usize {
            let mut digits = encoded;
            let mut operations = Vec::with_capacity(4);
            for step in 0..4 {
                let choice = digits % 6;
                digits /= 6;
                let state_index = (encoded + step) % states.len();
                operations.push(decode_operation(choice, times[start + step], state_index));
            }
            run(&format!("sweep-{start}-{encoded}"), &states, &operations);
        }
    }
}
