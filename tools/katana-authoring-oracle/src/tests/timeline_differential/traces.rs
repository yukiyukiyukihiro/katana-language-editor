use super::support::{Op, run, state};

fn boundary_trace() -> Vec<Op> {
    vec![
        Op::Undo(0),
        Op::Redo(0),
        Op::Feed(4.0, 0),
        Op::Feed(4.0, 0),
        Op::Feed(4.75, 0),
        Op::Feed(5.0, 1),
        Op::Feed(5.0, 2),
    ]
}

fn stable_trace() -> Vec<Op> {
    vec![
        Op::Feed(0.0, 0),
        Op::Feed(1.0, 1),
        Op::Feed(1.999_999_9, 1),
        Op::Feed(2.0, 1),
    ]
}

fn stable_rounding_trace() -> Vec<Op> {
    vec![
        Op::Feed(0.0, 0),
        Op::Feed(1.0, 1),
        Op::Feed(1.999_999_99, 1),
        Op::UndoCurrent,
        Op::RedoCurrent,
    ]
}

fn changing_trace() -> Vec<Op> {
    vec![
        Op::Feed(0.0, 0),
        Op::Feed(1.0, 1),
        Op::Feed(30.999_998, 2),
        Op::Feed(31.0, 3),
        Op::Undo(3),
        Op::Redo(0),
    ]
}

fn external_branch_trace() -> Vec<Op> {
    vec![
        Op::Feed(0.0, 3),
        Op::Checkpoint(2),
        Op::Checkpoint(4),
        Op::Undo(4),
        Op::Redo(3),
        Op::Undo(4),
        Op::Feed(1.0, 5),
        Op::Redo(5),
    ]
}

fn affinity_trace() -> Vec<Op> {
    vec![
        Op::Feed(0.0, 0),
        Op::Checkpoint(6),
        Op::Checkpoint(7),
        Op::UndoCurrent,
        Op::RedoCurrent,
    ]
}

fn selection_hpos_trace() -> Vec<Op> {
    vec![
        Op::Feed(0.0, 3),
        Op::Feed(0.5, 8),
        Op::Feed(1.5, 8),
        Op::UndoCurrent,
        Op::RedoCurrent,
        Op::Feed(2.0, 9),
        Op::Feed(3.0, 9),
        Op::UndoCurrent,
        Op::RedoCurrent,
    ]
}

fn fixtures() -> Vec<super::support::State> {
    vec![
        state("", 0, 0, None, false),
        state("日", 1, 0, Some(4.5), true),
        state("日本", 2, 0, Some(8.0), false),
        state("日本語", 3, 1, Some(9.25), true),
        state("日本語\u{2B50}\u{FE0F}", 0, 5, Some(12.0), true),
        state("外部", 2, 0, None, false),
        state("同", 1, 0, Some(2.0), false),
        state("同", 1, 0, Some(2.0), true),
        state("日本語", 1, 3, Some(9.25), true),
        state("日本語", 1, 3, Some(18.5), true),
    ]
}

#[test]
fn reference_traces_cover_boundaries_payload_and_branches() {
    let states = fixtures();
    let traces = [
        ("empty-same-time", boundary_trace()),
        ("stable-f32", stable_trace()),
        ("stable-f32-early-checkpoint", stable_rounding_trace()),
        ("changing-thirty", changing_trace()),
        ("selection-external-branch", external_branch_trace()),
        ("affinity-hpos", affinity_trace()),
        ("same-text-selection-hpos", selection_hpos_trace()),
    ];
    for (name, operations) in traces {
        run(name, &states, &operations);
    }
}
